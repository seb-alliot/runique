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
#[path = "tests/windows.rs"]
mod tests;
