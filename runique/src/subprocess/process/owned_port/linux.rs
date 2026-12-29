//! Linux: the listeners asked of the kernel (`sock_diag`), their owners from
//! the open files of the processes of the tree.
use std::{
    collections::HashSet,
    fs, io,
    mem::size_of,
    net::IpAddr,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    path::Path,
};

use super::Listener;

/// A socket, by its inode.
pub(super) type ListenerId = u64;

/// Processes walked at most: a process that forks without end stops the
/// walk, not Runique.
const MAX_TREE: usize = 64;
/// Dumps asked again when the table changed while the kernel read it.
const MAX_DUMPS: usize = 4;
const SOCK_DIAG_BY_FAMILY: u16 = 20;
const TCP_LISTEN: u8 = 10;
const INET_DIAG_SKV6ONLY: u16 = 11;
const NLA_TYPE_MASK: u16 = 0x3fff;
const NLMSG_DONE: u16 = libc::NLMSG_DONE as u16;
const NLMSG_ERROR: u16 = libc::NLMSG_ERROR as u16;
/// `struct nlmsghdr`.
const HEADER: usize = 16;
/// `struct inet_diag_msg`, before its attributes.
const DIAG_MESSAGE: usize = 72;
/// Above what the kernel puts in one datagram of a dump.
const BUFFER: usize = 64 * 1024;

/// `struct nlmsghdr` then `struct inet_diag_req_v2`.
#[repr(C)]
struct DiagRequest {
    length: u32,
    kind: u16,
    flags: u16,
    seq: u32,
    pid: u32,
    family: u8,
    protocol: u8,
    ext: u8,
    pad: u8,
    states: u32,
    sport: u16,
    dport: u16,
    src: [u32; 4],
    dst: [u32; 4],
    interface: u32,
    cookie: [u32; 2],
}

// Sent as raw bytes: no padding may hide in it.
const _: () = assert!(size_of::<DiagRequest>() == 72);

/// The sockets listening on `port`, IPv4 and IPv6. The kernel walks its
/// listening table only: the cost never grows with the connections open on
/// the machine.
pub(super) fn listeners_on(port: u16) -> io::Result<Vec<Listener>> {
    let socket = diag_socket()?;
    let mut listeners = dump(&socket, libc::AF_INET, port)?;
    listeners.extend(ipv6_or_off(dump(&socket, libc::AF_INET6, port), || {
        Path::new("/proc/net/tcp6").exists()
    })?);
    Ok(listeners)
}

/// The IPv6 listeners, or none when IPv6 is off: no IPv6 socket exists then.
/// With IPv6 on, a missing answer would hide its listeners, so it stays an
/// error.
fn ipv6_or_off(
    asked: io::Result<Vec<Listener>>,
    ipv6_on: impl FnOnce() -> bool,
) -> io::Result<Vec<Listener>> {
    match asked {
        Err(error) if error.raw_os_error() == Some(libc::ENOENT) && !ipv6_on() => Ok(Vec::new()),
        asked => asked,
    }
}

fn diag_socket() -> io::Result<OwnedFd> {
    // SAFETY: a plain socket call; the descriptor is owned at once below.
    let fd = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC,
            libc::NETLINK_SOCK_DIAG,
        )
    };
    owned_fd(fd)
}

/// The descriptor a system call just opened; a negative one is its error.
fn owned_fd(fd: libc::c_int) -> io::Result<OwnedFd> {
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` was just opened, nothing else owns it.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// The listeners on `port` of `family`, from a dump read whole.
fn dump(socket: &OwnedFd, family: libc::c_int, port: u16) -> io::Result<Vec<Listener>> {
    let mut buffer = vec![0u8; BUFFER];
    complete_dump(|| {
        ask(socket, family as u8, port)?;
        let mut read = Dump::default();
        while !read.done {
            let chunk = receive(socket, &mut buffer)?;
            read.parse(chunk, port)?;
        }
        Ok(read)
    })
}

/// The listeners of the first dump `read_once` gives whole, asked again
/// while the table changes under it, `MAX_DUMPS` times at most.
fn complete_dump(mut read_once: impl FnMut() -> io::Result<Dump>) -> io::Result<Vec<Listener>> {
    for _ in 0..MAX_DUMPS {
        let read = read_once()?;
        if !read.interrupted {
            return Ok(read.listeners);
        }
    }
    Err(io::ErrorKind::Interrupted.into())
}

fn ask(socket: &OwnedFd, family: u8, port: u16) -> io::Result<()> {
    let request = DiagRequest {
        length: size_of::<DiagRequest>() as u32,
        kind: SOCK_DIAG_BY_FAMILY,
        flags: (libc::NLM_F_REQUEST | libc::NLM_F_DUMP) as u16,
        seq: 0,
        pid: 0,
        family,
        protocol: libc::IPPROTO_TCP as u8,
        ext: 0,
        pad: 0,
        states: 1 << TCP_LISTEN,
        sport: port.to_be(),
        dport: 0,
        src: [0; 4],
        dst: [0; 4],
        interface: 0,
        cookie: [0; 2],
    };
    // SAFETY: `request` is a C struct without padding, read whole.
    let sent = unsafe {
        libc::send(
            socket.as_raw_fd(),
            (&raw const request).cast(),
            size_of::<DiagRequest>(),
            0,
        )
    };
    match usize::try_from(sent) {
        Ok(sent) if sent == size_of::<DiagRequest>() => Ok(()),
        Ok(_) => Err(malformed()),
        Err(_) => Err(io::Error::last_os_error()),
    }
}

/// One datagram of the dump; one longer than `buffer` is an error, never
/// read cut.
fn receive<'a>(socket: &OwnedFd, buffer: &'a mut [u8]) -> io::Result<&'a [u8]> {
    loop {
        // SAFETY: `buffer` is writable for its whole length.
        let read = unsafe {
            libc::recv(
                socket.as_raw_fd(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                libc::MSG_TRUNC,
            )
        };
        match usize::try_from(read) {
            Ok(read) => return buffer.get(..read).ok_or_else(malformed),
            Err(_) => {
                let error = io::Error::last_os_error();
                if error.kind() != io::ErrorKind::Interrupted {
                    return Err(error);
                }
            }
        }
    }
}

/// What a dump gave so far.
#[derive(Default)]
struct Dump {
    listeners: Vec<Listener>,
    done: bool,
    /// The table changed while the kernel read it: the dump may miss some.
    interrupted: bool,
}

impl Dump {
    /// Reads the messages of one datagram.
    fn parse(&mut self, mut chunk: &[u8], port: u16) -> io::Result<()> {
        while !self.done && !chunk.is_empty() {
            let length = u32::from_ne_bytes(field(chunk, 0).ok_or_else(malformed)?) as usize;
            if length < HEADER || length > chunk.len() {
                return Err(malformed());
            }
            let kind = u16::from_ne_bytes(field(chunk, 4).ok_or_else(malformed)?);
            let flags = u16::from_ne_bytes(field(chunk, 6).ok_or_else(malformed)?);
            self.interrupted |= flags & libc::NLM_F_DUMP_INTR as u16 != 0;
            let body = &chunk[HEADER..length];
            match kind {
                NLMSG_DONE => self.done = true,
                NLMSG_ERROR => {
                    let code = i32::from_ne_bytes(field(body, 0).ok_or_else(malformed)?);
                    return Err(io::Error::from_raw_os_error(code.saturating_neg()));
                }
                SOCK_DIAG_BY_FAMILY => self.listeners.extend(listener(body, port)?),
                _ => {}
            }
            chunk = chunk.get(length.next_multiple_of(4)..).unwrap_or_default();
        }
        Ok(())
    }
}

/// The listener a `struct inet_diag_msg` describes, if it listens on `port`.
/// A message cut short is an error: a listener left out could be another
/// program's.
fn listener(message: &[u8], port: u16) -> io::Result<Option<Listener>> {
    if message.len() < DIAG_MESSAGE {
        return Err(malformed());
    }
    let [family, state] = field(message, 0).ok_or_else(malformed)?;
    let sport = u16::from_be_bytes(field(message, 4).ok_or_else(malformed)?);
    if state != TCP_LISTEN || sport != port {
        return Ok(None);
    }
    let ip = match i32::from(family) {
        libc::AF_INET => IpAddr::from(field::<4>(message, 8).ok_or_else(malformed)?),
        libc::AF_INET6 => IpAddr::from(field::<16>(message, 8).ok_or_else(malformed)?),
        _ => return Err(malformed()),
    };
    let inode = u32::from_ne_bytes(field(message, 68).ok_or_else(malformed)?);
    let v6_only = attribute(&message[DIAG_MESSAGE..], INET_DIAG_SKV6ONLY)
        .and_then(|value| value.first())
        .is_some_and(|&flag| flag != 0);
    Ok(Some(Listener {
        ip,
        v6_only,
        id: u64::from(inode),
    }))
}

/// The value of the attribute `kind`; `None` if absent or unreadable.
fn attribute(mut attributes: &[u8], kind: u16) -> Option<&[u8]> {
    while let Some(length) = field(attributes, 0).map(u16::from_ne_bytes) {
        let found = u16::from_ne_bytes(field(attributes, 2)?);
        let length = usize::from(length);
        if length < 4 || length > attributes.len() {
            return None;
        }
        if found & NLA_TYPE_MASK == kind {
            return attributes.get(4..length);
        }
        attributes = attributes
            .get(length.next_multiple_of(4)..)
            .unwrap_or_default();
    }
    None
}

/// `N` bytes of `data` from `at`.
fn field<const N: usize>(data: &[u8], at: usize) -> Option<[u8; N]> {
    data.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn malformed() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

/// How many of `listeners` the processes of the tree of `root_pid` hold.
/// The walk stops once all are found: Node holds a file for each connection
/// it serves, and its listening sockets come first.
pub(super) fn owned_by_tree(listeners: &[ListenerId], root_pid: u32) -> usize {
    let mut missing: HashSet<ListenerId> = listeners.iter().copied().collect();
    'walk: for pid in tree(root_pid) {
        for inode in sockets_of(pid) {
            if missing.is_empty() {
                break 'walk;
            }
            missing.remove(&inode);
        }
    }
    listeners
        .iter()
        .filter(|inode| !missing.contains(inode))
        .count()
}

/// `root_pid` and its descendants, from the `children` list of each thread.
fn tree(root_pid: u32) -> Vec<u32> {
    tree_from(root_pid, children_of)
}

/// `root_pid` then its descendants, breadth first, `MAX_TREE` at most
/// whatever `children` gives.
fn tree_from(root_pid: u32, children: impl Fn(u32) -> Vec<u32>) -> Vec<u32> {
    let mut tree = vec![root_pid];
    let mut next = 0;
    while next < tree.len() && tree.len() < MAX_TREE {
        let pid = tree[next];
        next += 1;
        tree.extend(children(pid));
    }
    tree.truncate(MAX_TREE);
    tree
}

/// The children of `pid`, from the `children` list of each of its threads.
fn children_of(pid: u32) -> Vec<u32> {
    let Ok(tasks) = fs::read_dir(format!("/proc/{pid}/task")) else {
        return Vec::new();
    };
    tasks
        .flatten()
        .filter_map(|task| fs::read_to_string(task.path().join("children")).ok())
        .flat_map(|children| {
            children
                .split_whitespace()
                .filter_map(|child| child.parse::<u32>().ok())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The inodes of the sockets `pid` holds open.
fn sockets_of(pid: u32) -> impl Iterator<Item = ListenerId> {
    fs::read_dir(format!("/proc/{pid}/fd"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|fd| fs::read_link(fd.path()).ok())
        .filter_map(|target| socket_inode(&target))
}

/// The inode of a `socket:[inode]` link; `None` for any other file.
fn socket_inode(target: &Path) -> Option<ListenerId> {
    target
        .to_str()?
        .strip_prefix("socket:[")?
        .strip_suffix(']')?
        .parse()
        .ok()
}

#[cfg(test)]
#[path = "tests/linux.rs"]
mod tests;
