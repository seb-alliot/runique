//! Whether the process Runique started, or one of its descendants, is what a
//! connection to the upstream reaches, read from the system (`cfg`: Linux,
//! Windows).
use std::net::{IpAddr, SocketAddr};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux::{ListenerId, listeners_on, owned_by_tree};
#[cfg(windows)]
use windows::{ListenerId, connection_owner, listeners_on, owned_by_tree};

/// A socket listening on the port, as the system gives it.
#[derive(Debug)]
struct Listener {
    /// The address it is bound to.
    ip: IpAddr,
    /// An IPv6 socket that refuses IPv4; `false` when the system doesn't say.
    v6_only: bool,
    id: ListenerId,
}

impl Listener {
    /// Whether a connection to `target` can land on this socket. Unknown
    /// `v6_only` reads as `false`: an IPv6 wildcard then counts for IPv4 too.
    fn reaches(&self, target: IpAddr) -> bool {
        match (self.ip, target.to_canonical()) {
            (IpAddr::V4(ip), IpAddr::V4(target)) => ip == target || ip.is_unspecified(),
            (IpAddr::V6(ip), IpAddr::V6(target)) => ip == target || ip.is_unspecified(),
            (IpAddr::V6(ip), IpAddr::V4(target)) => {
                !self.v6_only && (ip.is_unspecified() || ip.to_ipv4_mapped() == Some(target))
            }
            (IpAddr::V4(_), IpAddr::V6(_)) => false,
        }
    }
}

/// Collect: every socket listening on the port.
struct PortListeners {
    listeners: Vec<Listener>,
}

impl PortListeners {
    fn collect_data(port: u16) -> std::io::Result<Self> {
        Ok(Self {
            listeners: listeners_on(port)?,
        })
    }
}

/// Treat: the listeners a connection to `target` can land on, and how many
/// of them the process tree holds. A socket on another address of the port
/// is left out: another program listening there reaches none of the
/// connections and blocks nothing.
struct ReachingOwners {
    #[cfg_attr(windows, allow(dead_code))]
    reaching: usize,
    owned: usize,
}

impl ReachingOwners {
    fn treat(listeners: PortListeners, root_pid: u32, target: IpAddr) -> Self {
        let reaching: Vec<ListenerId> = listeners
            .listeners
            .into_iter()
            .filter(|listener| listener.reaches(target))
            .map(|listener| listener.id)
            .collect();
        Self {
            reaching: reaching.len(),
            owned: owned_by_tree(&reaching, root_pid),
        }
    }
}

/// Validate, before the port is published: the process tree listens where
/// the connections to the target go. Each connection is checked again.
struct ListenedByTree;

impl ListenedByTree {
    fn validate(owners: ReachingOwners) -> Option<Self> {
        (owners.owned > 0).then_some(Self)
    }
}

/// Whether `root_pid` or one of its descendants listens where connections to
/// `target` go: any error reads as `false`. Blocking (it reads the system's
/// tables).
pub(crate) fn owned_port(root_pid: u32, target: SocketAddr) -> bool {
    root_pid != 0
        && PortListeners::collect_data(target.port())
            .map(|listeners| ReachingOwners::treat(listeners, root_pid, target.ip()))
            .is_ok_and(|owners| ListenedByTree::validate(owners).is_some())
}

/// Validate, for an open connection: it reached the process tree, never
/// another program.
struct OwnedConnection;

#[cfg(target_os = "linux")]
impl OwnedConnection {
    fn validate(owners: ReachingOwners) -> Option<Self> {
        (owners.reaching > 0 && owners.owned == owners.reaching).then_some(Self)
    }
}

/// Whether the connection from `local` to `peer` reached `root_pid` or one
/// of its descendants: any error reads as `false`. Blocking.
///
/// Linux: a connection not accepted yet has no file in any process, so the
/// listeners it can land on are checked, and all of them must be the tree's.
/// The kernel refuses another user a socket listening where the tree's
/// listens, so none can take the connection in its place.
#[cfg(target_os = "linux")]
pub(crate) fn owned_connection(root_pid: u32, _local: SocketAddr, peer: SocketAddr) -> bool {
    root_pid != 0
        && PortListeners::collect_data(peer.port())
            .map(|listeners| ReachingOwners::treat(listeners, root_pid, peer.ip()))
            .is_ok_and(|owners| OwnedConnection::validate(owners).is_some())
}

/// Collect: the process holding the far end of the connection.
#[cfg(windows)]
struct ConnectionOwner {
    owner: Option<ListenerId>,
}

#[cfg(windows)]
impl ConnectionOwner {
    fn collect_data(local: SocketAddr, peer: SocketAddr) -> std::io::Result<Self> {
        Ok(Self {
            owner: connection_owner(local, peer)?,
        })
    }
}

/// Treat: whether the process tree holds it.
#[cfg(windows)]
struct ConnectionInTree {
    owned: bool,
}

#[cfg(windows)]
impl ConnectionInTree {
    fn treat(holder: ConnectionOwner, root_pid: u32) -> Self {
        Self {
            owned: holder
                .owner
                .is_some_and(|owner| owned_by_tree(&[owner], root_pid) == 1),
        }
    }
}

#[cfg(windows)]
impl OwnedConnection {
    fn validate(holder: ConnectionInTree) -> Option<Self> {
        holder.owned.then_some(Self)
    }
}

/// Whether the connection from `local` to `peer` reached `root_pid` or one
/// of its descendants: any error reads as `false`. Blocking.
///
/// Windows: the connection's own row is checked, not the listeners. Windows
/// may let another user listen on a narrower address than the tree's
/// wildcard, take the connection, then close its listener before any check.
#[cfg(windows)]
pub(crate) fn owned_connection(root_pid: u32, local: SocketAddr, peer: SocketAddr) -> bool {
    root_pid != 0
        && ConnectionOwner::collect_data(local, peer)
            .map(|holder| ConnectionInTree::treat(holder, root_pid))
            .is_ok_and(|holder| OwnedConnection::validate(holder).is_some())
}

#[cfg(test)]
mod tests {
    use std::{
        net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream},
        process::{Child, Command},
        time::{Duration, Instant},
    };

    #[cfg(target_os = "linux")]
    use super::OwnedConnection;
    use super::{ListenedByTree, Listener, ReachingOwners, owned_connection, owned_port};
    use crate::utils::{free_port, node_installed};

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
}
