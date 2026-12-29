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
