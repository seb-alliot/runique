//! Windows: the listeners and their owner from the TCP tables, the
//! descendants from a snapshot of the processes, checked against their
//! creation times.
use std::{
    collections::HashMap,
    io,
    mem::size_of,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
};

use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_INSUFFICIENT_BUFFER, FILETIME, HANDLE, INVALID_HANDLE_VALUE, NO_ERROR,
    },
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, TCP_TABLE_CLASS,
        TCP_TABLE_OWNER_PID_CONNECTIONS, TCP_TABLE_OWNER_PID_LISTENER,
    },
    Networking::WinSock::{AF_INET, AF_INET6},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    },
};

use super::Listener;

/// A socket, by the process that owns it.
pub(super) type ListenerId = u32;

/// Parents walked up at most from a listener's owner.
const MAX_DEPTH: usize = 16;
/// Reads of a table that keeps growing between two calls before giving up.
const MAX_READS: usize = 8;

/// A row of a TCP table owned by a process.
trait OwnedRow: Copy {
    fn local(&self) -> SocketAddr;
    fn remote(&self) -> SocketAddr;
    fn owner(&self) -> u32;
}

impl OwnedRow for MIB_TCPROW_OWNER_PID {
    fn local(&self) -> SocketAddr {
        SocketAddr::new(v4(self.dwLocalAddr), port(self.dwLocalPort))
    }
    fn remote(&self) -> SocketAddr {
        SocketAddr::new(v4(self.dwRemoteAddr), port(self.dwRemotePort))
    }
    fn owner(&self) -> u32 {
        self.dwOwningPid
    }
}

impl OwnedRow for MIB_TCP6ROW_OWNER_PID {
    fn local(&self) -> SocketAddr {
        SocketAddr::new(
            Ipv6Addr::from(self.ucLocalAddr).into(),
            port(self.dwLocalPort),
        )
    }
    fn remote(&self) -> SocketAddr {
        SocketAddr::new(
            Ipv6Addr::from(self.ucRemoteAddr).into(),
            port(self.dwRemotePort),
        )
    }
    fn owner(&self) -> u32 {
        self.dwOwningPid
    }
}

/// The sockets listening on `port`, IPv4 and IPv6. Windows doesn't say
/// which IPv6 sockets refuse IPv4: all read as accepting it.
pub(super) fn listeners_on(port: u16) -> io::Result<Vec<Listener>> {
    let mut listeners = listening_on::<MIB_TCPROW_OWNER_PID>(AF_INET, port)?;
    listeners.extend(listening_on::<MIB_TCP6ROW_OWNER_PID>(AF_INET6, port)?);
    Ok(listeners)
}

fn listening_on<Row: OwnedRow>(family: u16, port: u16) -> io::Result<Vec<Listener>> {
    Ok(listeners_in(
        &table_rows::<Row>(family, TCP_TABLE_OWNER_PID_LISTENER)?,
        port,
    ))
}

/// The listeners of `rows` on `port`.
fn listeners_in<Row: OwnedRow>(rows: &[Row], port: u16) -> Vec<Listener> {
    rows.iter()
        .filter(|row| row.local().port() == port)
        .map(|row| Listener {
            ip: row.local().ip(),
            v6_only: false,
            id: row.owner(),
        })
        .collect()
}

/// The process holding the far end of the connection from `local` to
/// `peer`: the row whose local end is `peer` and remote end is `local`.
pub(super) fn connection_owner(local: SocketAddr, peer: SocketAddr) -> io::Result<Option<u32>> {
    match peer {
        SocketAddr::V4(_) => owner_of::<MIB_TCPROW_OWNER_PID>(AF_INET, local, peer),
        SocketAddr::V6(_) => owner_of::<MIB_TCP6ROW_OWNER_PID>(AF_INET6, local, peer),
    }
}

fn owner_of<Row: OwnedRow>(
    family: u16,
    local: SocketAddr,
    peer: SocketAddr,
) -> io::Result<Option<u32>> {
    Ok(owner_in(
        &table_rows::<Row>(family, TCP_TABLE_OWNER_PID_CONNECTIONS)?,
        local,
        peer,
    ))
}

/// The owner of the row of `rows` whose local end is `peer` and remote end
/// is `local`: the far end, never the near one Runique holds.
fn owner_in<Row: OwnedRow>(rows: &[Row], local: SocketAddr, peer: SocketAddr) -> Option<u32> {
    rows.iter()
        .find(|row| row.local() == peer && row.remote() == local)
        .map(OwnedRow::owner)
}

/// An IPv4 address as a row holds it: in network order.
fn v4(raw: u32) -> IpAddr {
    Ipv4Addr::from(raw.to_ne_bytes()).into()
}

/// A port as a row holds it: in network order, in the low 16 bits.
fn port(raw: u32) -> u16 {
    u16::from_be(raw as u16)
}

/// The rows of class `class` of the TCP table of `family`.
fn table_rows<Row: OwnedRow>(family: u16, class: TCP_TABLE_CLASS) -> io::Result<Vec<Row>> {
    let table = read_growing(|buffer, size| {
        // SAFETY: `buffer` holds at least `size` writable bytes.
        unsafe {
            GetExtendedTcpTable(
                buffer.as_mut_ptr().cast(),
                size,
                0,
                u32::from(family),
                class,
                0,
            )
        }
    })?;
    Ok(rows(&table))
}

/// The buffer `read` fills, grown to the size it asks while the table grows
/// between two calls, `MAX_READS` times at most.
fn read_growing(mut read: impl FnMut(&mut [u32], &mut u32) -> u32) -> io::Result<Vec<u32>> {
    let mut size = 0u32;
    for _ in 0..MAX_READS {
        // u32 cells: the table's count and rows are 4-byte aligned.
        let mut buffer = vec![0u32; (size as usize).div_ceil(4).max(1)];
        match read(&mut buffer, &mut size) {
            NO_ERROR => return Ok(buffer),
            ERROR_INSUFFICIENT_BUFFER => continue,
            code => return Err(io::Error::from_raw_os_error(code as i32)),
        }
    }
    Err(io::Error::from_raw_os_error(
        ERROR_INSUFFICIENT_BUFFER as i32,
    ))
}

/// The rows after the count, never more than `buffer` holds.
fn rows<Row: OwnedRow>(buffer: &[u32]) -> Vec<Row> {
    let count = buffer[0] as usize;
    let room = (buffer.len() - 1) * size_of::<u32>() / size_of::<Row>();
    // SAFETY: the rows start right after the count, inside `buffer`.
    let first = unsafe { buffer.as_ptr().add(1) }.cast::<Row>();
    (0..count.min(room))
        // SAFETY: row `i` lies inside `buffer` (`i < room`).
        .map(|i| unsafe { first.add(i).read_unaligned() })
        .collect()
}

/// How many of `listeners` are owned by `root_pid` or one of its
/// descendants.
pub(super) fn owned_by_tree(listeners: &[ListenerId], root_pid: u32) -> usize {
    let mut parents: Option<HashMap<u32, u32>> = None;
    listeners
        .iter()
        .filter(|&&owner| {
            owner == root_pid
                || descends_from(
                    owner,
                    root_pid,
                    parents.get_or_insert_with(parent_pids),
                    created,
                )
        })
        .count()
}

/// Whether `pid` descends from `root`. Each parent up the chain must have
/// been created before its child: a parent id that died and was given to a
/// later process breaks the chain, so a stranger never passes for a
/// descendant.
fn descends_from(
    pid: u32,
    root: u32,
    parents: &HashMap<u32, u32>,
    created: impl Fn(u32) -> Option<u64>,
) -> bool {
    let mut child = pid;
    let Some(mut child_created) = created(child) else {
        return false;
    };
    for _ in 0..MAX_DEPTH {
        let Some(&parent) = parents.get(&child) else {
            return false;
        };
        if parent == 0 || parent == child {
            return false;
        }
        let Some(parent_created) = created(parent) else {
            return false;
        };
        if parent_created > child_created {
            return false;
        }
        if parent == root {
            return true;
        }
        child = parent;
        child_created = parent_created;
    }
    false
}

/// The parent of every process, from a snapshot of the system.
fn parent_pids() -> HashMap<u32, u32> {
    let mut parents = HashMap::new();
    // SAFETY: a snapshot of every process, closed by `Handle`.
    let Some(snapshot) = Handle::new(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) })
    else {
        return parents;
    };
    // SAFETY: a plain C struct, all zeroes is a valid value.
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    // SAFETY: `entry` is sized as the API asks.
    let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
    while more {
        parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
    }
    parents
}

/// When `pid` was created, in 100 ns ticks; `None` if it can't be opened.
fn created(pid: u32) -> Option<u64> {
    // SAFETY: opened for its times only, closed by `Handle`.
    let process = Handle::new(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })?;
    let (mut creation, mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: four writable FILETIME.
    let read =
        unsafe { GetProcessTimes(process.0, &mut creation, &mut exit, &mut kernel, &mut user) };
    (read != 0)
        .then(|| (u64::from(creation.dwHighDateTime) << 32) | u64::from(creation.dwLowDateTime))
}

/// A handle closed when dropped.
struct Handle(HANDLE);

impl Handle {
    fn new(handle: HANDLE) -> Option<Self> {
        (!handle.is_null() && handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: a handle this struct alone owns.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::Cell,
        collections::HashMap,
        net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    };

    use windows_sys::Win32::{
        Foundation::{ERROR_ACCESS_DENIED, ERROR_INSUFFICIENT_BUFFER, NO_ERROR},
        NetworkManagement::IpHelper::{MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID},
    };

    use super::{
        MAX_DEPTH, MAX_READS, OwnedRow, descends_from, listeners_in, owned_by_tree, owner_in, port,
        read_growing, rows, v4,
    };

    /// An IPv4 row from `local` to `remote`, owned by `owner`.
    fn row(local: SocketAddr, remote: SocketAddr, owner: u32) -> MIB_TCPROW_OWNER_PID {
        let raw = |addr: SocketAddr| match addr.ip() {
            IpAddr::V4(ip) => u32::from_ne_bytes(ip.octets()),
            IpAddr::V6(_) => unreachable!(),
        };
        MIB_TCPROW_OWNER_PID {
            dwState: 0,
            dwLocalAddr: raw(local),
            dwLocalPort: u32::from(local.port().to_be()),
            dwRemoteAddr: raw(remote),
            dwRemotePort: u32::from(remote.port().to_be()),
            dwOwningPid: owner,
        }
    }

    fn at(ip: [u8; 4], port: u16) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::from(ip), port))
    }

    /// Creation times by pid; a pid missing can't be opened.
    fn times(created: &[(u32, u64)]) -> impl Fn(u32) -> Option<u64> + use<> {
        let created: HashMap<u32, u64> = created.iter().copied().collect();
        move |pid| created.get(&pid).copied()
    }

    #[test]
    fn the_port_is_read_in_network_order() {
        assert_eq!(port(u32::from(8080u16.to_be())), 8080);
    }

    #[test]
    fn the_address_is_read_in_network_order() {
        let raw = u32::from_ne_bytes([127, 0, 0, 2]);
        assert_eq!(v4(raw), IpAddr::from(Ipv4Addr::new(127, 0, 0, 2)));
    }

    #[test]
    fn an_ipv6_row_gives_both_ends() {
        let row = MIB_TCP6ROW_OWNER_PID {
            ucLocalAddr: Ipv6Addr::LOCALHOST.octets(),
            dwLocalScopeId: 0,
            dwLocalPort: u32::from(443u16.to_be()),
            ucRemoteAddr: Ipv6Addr::LOCALHOST.octets(),
            dwRemoteScopeId: 0,
            dwRemotePort: u32::from(50_000u16.to_be()),
            dwState: 0,
            dwOwningPid: 7,
        };
        assert_eq!(row.local(), SocketAddr::from((Ipv6Addr::LOCALHOST, 443)));
        assert_eq!(
            row.remote(),
            SocketAddr::from((Ipv6Addr::LOCALHOST, 50_000))
        );
        assert_eq!(row.owner(), 7);
    }

    #[test]
    fn only_the_listeners_of_the_port_are_kept() {
        let listening = [
            row(at([127, 0, 0, 1], 8080), at([0, 0, 0, 0], 0), 1),
            row(at([127, 0, 0, 2], 8080), at([0, 0, 0, 0], 0), 2),
            row(at([127, 0, 0, 1], 9090), at([0, 0, 0, 0], 0), 3),
        ];
        let found = listeners_in(&listening, 8080);
        let owners: Vec<(IpAddr, u32)> = found.iter().map(|l| (l.ip, l.id)).collect();
        assert_eq!(
            owners,
            [
                (Ipv4Addr::new(127, 0, 0, 1).into(), 1),
                (Ipv4Addr::new(127, 0, 0, 2).into(), 2)
            ]
        );
        assert!(found.iter().all(|l| !l.v6_only));
    }

    #[test]
    fn the_far_end_of_the_connection_gives_the_owner() {
        let (local, peer) = (at([127, 0, 0, 1], 50_000), at([127, 0, 0, 1], 8080));
        let connections = [
            // Runique's own end: never taken for the other side.
            row(local, peer, 100),
            row(at([127, 0, 0, 1], 8080), at([127, 0, 0, 1], 50_001), 300),
            row(peer, local, 200),
        ];
        assert_eq!(owner_in(&connections, local, peer), Some(200));
        assert_eq!(owner_in(&connections[..2], local, peer), None);
        assert_eq!(owner_in::<MIB_TCPROW_OWNER_PID>(&[], local, peer), None);
    }

    #[test]
    fn rows_are_read_after_the_count() {
        let first = row(at([127, 0, 0, 1], 1), at([127, 0, 0, 1], 2), 11);
        let second = row(at([127, 0, 0, 1], 3), at([127, 0, 0, 1], 4), 22);
        let mut buffer = vec![2u32];
        for found in [first, second] {
            buffer.extend([
                found.dwState,
                found.dwLocalAddr,
                found.dwLocalPort,
                found.dwRemoteAddr,
                found.dwRemotePort,
                found.dwOwningPid,
            ]);
        }
        let read: Vec<u32> = rows::<MIB_TCPROW_OWNER_PID>(&buffer)
            .iter()
            .map(OwnedRow::owner)
            .collect();
        assert_eq!(read, [11, 22]);
    }

    #[test]
    fn a_count_above_the_buffer_reads_only_what_it_holds() {
        let mut buffer = vec![1000u32];
        buffer.extend([0, 0, 0, 0, 0, 33]);
        buffer.extend([0, 0, 0]);
        assert_eq!(rows::<MIB_TCPROW_OWNER_PID>(&buffer).len(), 1);
        assert!(rows::<MIB_TCPROW_OWNER_PID>(&[1000]).is_empty());
        assert!(rows::<MIB_TCPROW_OWNER_PID>(&[0, 1, 2, 3, 4, 5, 6]).is_empty());
    }

    #[test]
    fn a_table_read_at_once_is_kept() {
        let calls = Cell::new(0);
        let table = read_growing(|buffer, _| {
            calls.set(calls.get() + 1);
            buffer[0] = 42;
            NO_ERROR
        })
        .unwrap();
        assert_eq!((calls.get(), table[0]), (1, 42));
    }

    #[test]
    fn the_buffer_grows_to_the_size_asked() {
        let calls = Cell::new(0);
        let table = read_growing(|buffer, size| {
            calls.set(calls.get() + 1);
            if buffer.len() * 4 < 100 {
                *size = 100;
                return ERROR_INSUFFICIENT_BUFFER;
            }
            NO_ERROR
        })
        .unwrap();
        assert_eq!(calls.get(), 2);
        assert!(table.len() * 4 >= 100);
    }

    #[test]
    fn a_table_growing_without_end_is_an_error() {
        let calls = Cell::new(0);
        let error = read_growing(|buffer, size| {
            calls.set(calls.get() + 1);
            *size = (buffer.len() as u32 + 1) * 4;
            ERROR_INSUFFICIENT_BUFFER
        })
        .unwrap_err();
        assert_eq!(calls.get(), MAX_READS);
        assert_eq!(error.raw_os_error(), Some(ERROR_INSUFFICIENT_BUFFER as i32));
    }

    #[test]
    fn another_failure_stops_at_once() {
        let calls = Cell::new(0);
        let error = read_growing(|_, _| {
            calls.set(calls.get() + 1);
            ERROR_ACCESS_DENIED
        })
        .unwrap_err();
        assert_eq!(calls.get(), 1);
        assert_eq!(error.raw_os_error(), Some(ERROR_ACCESS_DENIED as i32));
    }

    #[test]
    fn a_child_and_a_grandchild_descend_from_the_root() {
        let parents = HashMap::from([(2, 1), (3, 2)]);
        let created = times(&[(1, 10), (2, 20), (3, 30)]);
        assert!(descends_from(2, 1, &parents, &created));
        assert!(descends_from(3, 1, &parents, &created));
        assert!(!descends_from(1, 3, &parents, &created));
    }

    #[test]
    fn a_parent_id_given_again_to_a_later_process_breaks_the_chain() {
        // 1 died, its id went to a process created after 2.
        let parents = HashMap::from([(2, 1)]);
        assert!(!descends_from(2, 1, &parents, times(&[(1, 50), (2, 20)])));
        // Up the chain too.
        let parents = HashMap::from([(3, 2), (2, 1)]);
        assert!(!descends_from(
            3,
            1,
            &parents,
            times(&[(1, 40), (2, 20), (3, 30)])
        ));
    }

    #[test]
    fn a_process_that_can_t_be_read_breaks_the_chain() {
        let parents = HashMap::from([(2, 1)]);
        assert!(!descends_from(2, 1, &parents, times(&[(1, 10)])));
        assert!(!descends_from(2, 1, &parents, times(&[(2, 20)])));
        assert!(!descends_from(
            2,
            1,
            &HashMap::new(),
            times(&[(1, 10), (2, 20)])
        ));
    }

    #[test]
    fn an_idle_or_looping_parent_ends_the_walk() {
        let created = times(&[(0, 1), (1, 10), (2, 20), (3, 30)]);
        assert!(!descends_from(2, 1, &HashMap::from([(2, 0)]), &created));
        assert!(!descends_from(2, 1, &HashMap::from([(2, 2)]), &created));
        let cycle = HashMap::from([(2, 3), (3, 2)]);
        assert!(!descends_from(2, 1, &cycle, times(&[(2, 20), (3, 20)])));
    }

    #[test]
    fn the_walk_stops_at_its_depth() {
        // Chain root=1 <- 2 <- ... <- n, each created after its parent.
        let chain = |n: u32| {
            let parents: HashMap<u32, u32> = (2..=n).map(|pid| (pid, pid - 1)).collect();
            let created: Vec<(u32, u64)> = (1..=n).map(|pid| (pid, u64::from(pid))).collect();
            (parents, times(&created))
        };
        let depth = MAX_DEPTH as u32;
        let (parents, created) = chain(depth + 1);
        assert!(descends_from(depth + 1, 1, &parents, &created));
        let (parents, created) = chain(depth + 2);
        assert!(!descends_from(depth + 2, 1, &parents, &created));
    }

    #[test]
    fn the_root_owns_its_own_sockets_without_any_walk() {
        assert_eq!(owned_by_tree(&[7, 7], 7), 2);
        assert_eq!(owned_by_tree(&[], 7), 0);
    }
}
