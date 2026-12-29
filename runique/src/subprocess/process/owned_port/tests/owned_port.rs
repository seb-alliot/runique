use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream},
    process::{Child, Command},
    time::{Duration, Instant},
};

#[cfg(target_os = "linux")]
use super::OwnedConnection;
use super::{ListenedByTree, Listener, ReachingOwners, owned_connection, owned_port};
use crate::{subprocess::process::free_port, test_support::node_installed};

fn listening() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    (listener, addr)
}

/// A process that stays up without listening.
fn idle() -> Child {
    if cfg!(windows) {
        Command::new("cmd")
            .args(["/C", "ping", "-n", "30", "127.0.0.1", ">NUL"])
            .spawn()
            .unwrap()
    } else {
        Command::new("sh").args(["-c", "sleep 30"]).spawn().unwrap()
    }
}

fn stop(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Node listening with `options` (those of `server.listen`) until
/// killed; it exits if it can't listen.
fn node_listening(options: &str) -> Child {
    Command::new("node")
        .arg("-e")
        .arg(format!(
            "require('node:net').createServer().listen({options}); setTimeout(() => {{}}, 30000);"
        ))
        .spawn()
        .unwrap()
}

/// Until `child` listens where connections to `target` go: `false` if
/// it exits first (it could not listen there).
fn listens_or_exits(child: &mut Child, target: SocketAddr) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !owned_port(child.id(), target) {
        if child.try_wait().unwrap().is_some() {
            return false;
        }
        assert!(Instant::now() < deadline, "node never listened");
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

fn connected(addr: SocketAddr) -> (TcpStream, SocketAddr, SocketAddr) {
    let stream = TcpStream::connect(addr).unwrap();
    let (local, peer) = (stream.local_addr().unwrap(), stream.peer_addr().unwrap());
    (stream, local, peer)
}

fn owners(reaching: usize, owned: usize) -> ReachingOwners {
    ReachingOwners { reaching, owned }
}

fn listener(ip: IpAddr, v6_only: bool) -> Listener {
    Listener {
        ip,
        v6_only,
        id: Default::default(),
    }
}

#[test]
fn this_process_owns_the_port_it_listens_on() {
    let (_listener, addr) = listening();
    assert!(owned_port(std::process::id(), addr));
}

#[test]
fn another_process_does_not_own_it() {
    let (_listener, addr) = listening();
    let other = idle();
    assert!(!owned_port(other.id(), addr));
    stop(other);
}

#[test]
fn nobody_owns_a_port_nothing_listens_on() {
    let port = free_port(Ipv4Addr::LOCALHOST.into()).unwrap();
    let target = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port);
    assert!(!owned_port(std::process::id(), target));
}

#[test]
fn no_process_owns_nothing() {
    let (_listener, addr) = listening();
    assert!(!owned_port(0, addr));
    let stream = TcpStream::connect(addr).unwrap();
    assert!(!owned_connection(
        0,
        stream.local_addr().unwrap(),
        stream.peer_addr().unwrap()
    ));
}

#[test]
fn a_connection_not_accepted_yet_belongs_to_the_listener() {
    let (listener, addr) = listening();
    let stream = TcpStream::connect(addr).unwrap();
    let (local, peer) = (stream.local_addr().unwrap(), stream.peer_addr().unwrap());
    assert!(owned_connection(std::process::id(), local, peer));
    let other = idle();
    assert!(!owned_connection(other.id(), local, peer));
    stop(other);
    let _accepted = listener.accept().unwrap();
    assert!(owned_connection(std::process::id(), local, peer));
}

#[test]
fn a_descendant_listening_counts_for_its_ancestor() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let port = free_port(Ipv4Addr::LOCALHOST.into()).unwrap();
    let target = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port);
    let mut node = node_listening(&format!("{port}, '127.0.0.1'"));
    assert!(listens_or_exits(&mut node, target));
    assert!(
        owned_port(std::process::id(), target),
        "node descends from this process"
    );
    let other = idle();
    assert!(!owned_port(other.id(), target));
    stop(other);
    stop(node);
}

#[test]
fn a_listener_on_another_address_of_the_port_blocks_nothing() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let (_listener, addr) = listening();
    let elsewhere = SocketAddr::new(Ipv4Addr::new(127, 0, 0, 2).into(), addr.port());
    let mut node = node_listening(&format!("{}, '127.0.0.2'", addr.port()));
    assert!(listens_or_exits(&mut node, elsewhere));
    assert!(!owned_port(node.id(), addr));
    let (_stream, local, peer) = connected(addr);
    assert!(owned_connection(std::process::id(), local, peer));
    stop(node);
}

#[test]
fn only_the_listeners_a_connection_can_land_on_count() {
    let target: IpAddr = Ipv4Addr::LOCALHOST.into();
    assert!(listener(Ipv4Addr::LOCALHOST.into(), false).reaches(target));
    assert!(listener(Ipv4Addr::UNSPECIFIED.into(), false).reaches(target));
    assert!(!listener(Ipv4Addr::new(127, 0, 0, 2).into(), false).reaches(target));
    assert!(listener(Ipv6Addr::UNSPECIFIED.into(), false).reaches(target));
    assert!(!listener(Ipv6Addr::UNSPECIFIED.into(), true).reaches(target));
    assert!(listener(Ipv4Addr::LOCALHOST.to_ipv6_mapped().into(), false).reaches(target));
    assert!(!listener(Ipv6Addr::LOCALHOST.into(), false).reaches(target));

    let target: IpAddr = Ipv6Addr::LOCALHOST.into();
    assert!(listener(Ipv6Addr::LOCALHOST.into(), true).reaches(target));
    assert!(listener(Ipv6Addr::UNSPECIFIED.into(), true).reaches(target));
    assert!(!listener(Ipv4Addr::UNSPECIFIED.into(), false).reaches(target));
    assert!(!listener(Ipv4Addr::LOCALHOST.into(), false).reaches(target));

    let mapped: IpAddr = Ipv4Addr::LOCALHOST.to_ipv6_mapped().into();
    assert!(listener(Ipv4Addr::LOCALHOST.into(), false).reaches(mapped));
}

#[test]
fn the_port_is_published_once_the_tree_listens_where_connections_go() {
    assert!(ListenedByTree::validate(owners(1, 1)).is_some());
    assert!(ListenedByTree::validate(owners(2, 1)).is_some());
    assert!(ListenedByTree::validate(owners(1, 0)).is_none());
    assert!(ListenedByTree::validate(owners(0, 0)).is_none());
}

#[cfg(target_os = "linux")]
#[test]
fn a_connection_is_owned_only_when_every_listener_it_can_land_on_is_the_tree_s() {
    assert!(OwnedConnection::validate(owners(1, 1)).is_some());
    assert!(OwnedConnection::validate(owners(3, 3)).is_some());
    assert!(OwnedConnection::validate(owners(2, 1)).is_none());
    assert!(OwnedConnection::validate(owners(1, 0)).is_none());
    assert!(OwnedConnection::validate(owners(0, 0)).is_none());
}

#[test]
fn an_ipv6_target_is_checked_the_same_way() {
    let Ok(listener) = TcpListener::bind("[::1]:0") else {
        eprintln!("IPv6 absent: test skipped");
        return;
    };
    let addr = listener.local_addr().unwrap();
    assert!(owned_port(std::process::id(), addr));
    let (_stream, local, peer) = connected(addr);
    assert!(owned_connection(std::process::id(), local, peer));
    let other = idle();
    assert!(!owned_port(other.id(), addr));
    assert!(!owned_connection(other.id(), local, peer));
    stop(other);
    let v4 = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), addr.port());
    assert!(
        !owned_port(std::process::id(), v4),
        "an IPv6 socket on ::1 gets no IPv4"
    );
}

#[test]
fn an_ipv6_only_listener_of_another_process_blocks_nothing_for_ipv4() {
    if !node_installed() || TcpListener::bind("[::1]:0").is_err() {
        eprintln!("node or IPv6 absent: test skipped");
        return;
    }
    let (_listener, addr) = listening();
    let ipv6 = SocketAddr::new(Ipv6Addr::LOCALHOST.into(), addr.port());
    let mut node = node_listening(&format!(
        "{{ port: {}, host: '::', ipv6Only: true }}",
        addr.port()
    ));
    if !listens_or_exits(&mut node, ipv6) {
        eprintln!("node could not listen on [::]: test skipped");
        return;
    }
    let (_stream, local, peer) = connected(addr);
    assert!(owned_connection(std::process::id(), local, peer));
    assert!(!owned_connection(node.id(), local, peer));
    // Windows doesn't say which IPv6 sockets refuse IPv4: there, Node's
    // `::` counts for IPv4 too, and only the connection check decides.
    #[cfg(windows)]
    assert!(owned_port(node.id(), addr));
    #[cfg(not(windows))]
    assert!(!owned_port(node.id(), addr));
    stop(node);
}

#[test]
fn a_narrower_listener_takes_the_connection_from_the_tree_s_wildcard() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    // Another program on 127.0.0.1:P, the tree on 0.0.0.0:P: the
    // connection lands on the narrower one. Linux refuses the second
    // listener; Windows may accept it.
    let (_listener, addr) = listening();
    let mut node = node_listening(&format!("{}, '0.0.0.0'", addr.port()));
    if !listens_or_exits(&mut node, addr) {
        eprintln!("the system refused the wildcard next to 127.0.0.1: test skipped");
        return;
    }
    let (_stream, local, peer) = connected(addr);
    assert!(!owned_connection(node.id(), local, peer));
    assert!(owned_connection(std::process::id(), local, peer));
    stop(node);
}

/// A socket listening on 127.0.0.1:`port` (0: any free one) with
/// `SO_REUSEPORT`, which another socket of the same user may share.
#[cfg(target_os = "linux")]
fn shared_listener(port: u16) -> TcpListener {
    use std::os::fd::{FromRawFd, OwnedFd};
    // SAFETY: plain socket calls on a descriptor owned at once.
    unsafe {
        let fd = libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0);
        assert!(fd >= 0);
        let fd = OwnedFd::from_raw_fd(fd);
        let one: libc::c_int = 1;
        let set = libc::setsockopt(
            std::os::fd::AsRawFd::as_raw_fd(&fd),
            libc::SOL_SOCKET,
            libc::SO_REUSEPORT,
            (&raw const one).cast(),
            size_of::<libc::c_int>() as libc::socklen_t,
        );
        assert_eq!(set, 0);
        let mut addr: libc::sockaddr_in = std::mem::zeroed();
        addr.sin_family = libc::AF_INET as libc::sa_family_t;
        addr.sin_port = port.to_be();
        addr.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
        let bound = libc::bind(
            std::os::fd::AsRawFd::as_raw_fd(&fd),
            (&raw const addr).cast(),
            size_of::<libc::sockaddr_in>() as libc::socklen_t,
        );
        assert_eq!(bound, 0);
        assert_eq!(libc::listen(std::os::fd::AsRawFd::as_raw_fd(&fd), 16), 0);
        TcpListener::from(fd)
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_port_shared_with_another_process_is_not_the_tree_s_alone() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let listener = shared_listener(0);
    let addr = listener.local_addr().unwrap();
    let mut node = node_listening(&format!(
        "{{ port: {}, host: '127.0.0.1', reusePort: true }}",
        addr.port()
    ));
    if !listens_or_exits(&mut node, addr) {
        eprintln!("node without reusePort: test skipped");
        return;
    }
    let (_stream, local, peer) = connected(addr);
    // Node listens there, but so does this process: not Node's alone.
    assert!(owned_port(node.id(), addr));
    assert!(!owned_connection(node.id(), local, peer));
    // Node descends from this process: both sockets are its tree's.
    assert!(owned_connection(std::process::id(), local, peer));
    stop(node);
}

#[cfg(target_os = "linux")]
#[test]
fn a_dump_longer_than_a_small_read_is_read_whole() {
    let first = shared_listener(0);
    let addr = first.local_addr().unwrap();
    // 64 listeners on one port: several kilobytes in each datagram.
    let _others: Vec<_> = (1..64).map(|_| shared_listener(addr.port())).collect();
    assert!(owned_port(std::process::id(), addr));
}

#[test]
#[ignore = "measure: hundreds of open connections"]
fn the_check_does_not_grow_with_the_open_connections() {
    let (listener, addr) = listening();
    let held: Vec<_> = (0..400)
        .map(|_| {
            let near = TcpStream::connect(addr).unwrap();
            (near, listener.accept().unwrap())
        })
        .collect();
    let (_stream, local, peer) = connected(addr);
    let rounds = 100;
    let start = Instant::now();
    for _ in 0..rounds {
        assert!(owned_connection(std::process::id(), local, peer));
    }
    let each = start.elapsed() / rounds;
    eprintln!("{} connections open: {each:?} per check", held.len());
    assert!(each < Duration::from_millis(5), "{each:?} per check");
}
