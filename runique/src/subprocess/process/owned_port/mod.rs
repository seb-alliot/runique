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
#[path = "tests/owned_port.rs"]
mod tests;
