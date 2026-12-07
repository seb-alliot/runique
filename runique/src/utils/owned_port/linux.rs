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
mod tests {
    use std::{
        cell::Cell,
        io,
        net::{IpAddr, Ipv4Addr, Ipv6Addr},
        path::Path,
        sync::mpsc,
        time::Duration,
    };

    use super::{
        DIAG_MESSAGE, Dump, HEADER, INET_DIAG_SKV6ONLY, Listener, MAX_DUMPS, MAX_TREE, NLMSG_DONE,
        NLMSG_ERROR, SOCK_DIAG_BY_FAMILY, TCP_LISTEN, attribute, complete_dump, ipv6_or_off,
        listener, owned_fd, receive, socket_inode, tree_from,
    };

    /// What `check` gives, run on a thread of its own: a loop that never
    /// ends fails the test instead of holding the whole run.
    fn within<T: Send + 'static>(check: impl FnOnce() -> T + Send + 'static) -> T {
        let (sent, received) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sent.send(check());
        });
        received
            .recv_timeout(Duration::from_secs(5))
            .expect("still running after 5 s, or panicked")
    }

    /// `children`, failing the test once asked far more often than the
    /// limit of the tree allows: a walk that never stops.
    fn bounded(children: impl Fn(u32) -> Vec<u32>) -> impl Fn(u32) -> Vec<u32> {
        let asked = Cell::new(0);
        move |pid| {
            asked.set(asked.get() + 1);
            assert!(asked.get() <= 10 * MAX_TREE, "the walk does not stop");
            children(pid)
        }
    }

    /// A `struct inet_diag_msg`, with the IPv6-only attribute when given.
    fn message(ip: IpAddr, state: u8, port: u16, inode: u32, v6_only: Option<u8>) -> Vec<u8> {
        let mut message = vec![0u8; DIAG_MESSAGE];
        message[0] = match ip {
            IpAddr::V4(_) => libc::AF_INET as u8,
            IpAddr::V6(_) => libc::AF_INET6 as u8,
        };
        message[1] = state;
        message[4..6].copy_from_slice(&port.to_be_bytes());
        match ip {
            IpAddr::V4(ip) => message[8..12].copy_from_slice(&ip.octets()),
            IpAddr::V6(ip) => message[8..24].copy_from_slice(&ip.octets()),
        }
        message[68..72].copy_from_slice(&inode.to_ne_bytes());
        if let Some(flag) = v6_only {
            message.extend(5u16.to_ne_bytes());
            message.extend(INET_DIAG_SKV6ONLY.to_ne_bytes());
            message.extend([flag, 0, 0, 0]);
        }
        message
    }

    /// `body` behind a `struct nlmsghdr` of `kind`, padded to 4 bytes.
    fn framed(kind: u16, flags: u16, body: &[u8]) -> Vec<u8> {
        let mut frame = Vec::new();
        frame.extend(((HEADER + body.len()) as u32).to_ne_bytes());
        frame.extend(kind.to_ne_bytes());
        frame.extend(flags.to_ne_bytes());
        frame.extend([0u8; 8]);
        frame.extend(body);
        frame.resize(frame.len().next_multiple_of(4), 0);
        frame
    }

    #[test]
    fn a_listening_socket_gives_its_address_and_inode() {
        let found = listener(
            &message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 424_242, None),
            8080,
        )
        .unwrap()
        .unwrap();
        assert_eq!(found.ip, IpAddr::from(Ipv4Addr::LOCALHOST));
        assert_eq!(found.id, 424_242);
        assert!(!found.v6_only);
    }

    #[test]
    fn the_v6_only_flag_is_read() {
        let on = message(Ipv6Addr::UNSPECIFIED.into(), TCP_LISTEN, 80, 1, Some(1));
        let off = message(Ipv6Addr::UNSPECIFIED.into(), TCP_LISTEN, 80, 1, Some(0));
        assert!(listener(&on, 80).unwrap().unwrap().v6_only);
        assert!(!listener(&off, 80).unwrap().unwrap().v6_only);
    }

    #[test]
    fn another_port_or_state_gives_nothing() {
        let listening = message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 7, None);
        assert!(listener(&listening, 8081).unwrap().is_none());
        let established = message(Ipv4Addr::LOCALHOST.into(), 1, 8080, 7, None);
        assert!(listener(&established, 8080).unwrap().is_none());
    }

    #[test]
    fn a_message_cut_short_is_an_error() {
        let whole = message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 7, None);
        assert!(listener(&whole[..DIAG_MESSAGE - 1], 8080).is_err());
        let mut dump = Dump::default();
        let frame = framed(SOCK_DIAG_BY_FAMILY, 0, &whole);
        assert!(dump.parse(&frame[..frame.len() - 8], 8080).is_err());
    }

    #[test]
    fn a_dump_reads_every_message_until_done() {
        let mut chunk = framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 1, None),
        );
        chunk.extend(framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv6Addr::UNSPECIFIED.into(), TCP_LISTEN, 8080, 2, Some(1)),
        ));
        chunk.extend(framed(NLMSG_DONE, 0, &[0; 4]));
        let mut dump = Dump::default();
        dump.parse(&chunk, 8080).unwrap();
        assert!(dump.done && !dump.interrupted);
        let inodes: Vec<u64> = dump.listeners.iter().map(|found| found.id).collect();
        assert_eq!(inodes, [1, 2]);
    }

    #[test]
    fn an_interrupted_dump_is_marked() {
        let chunk = framed(NLMSG_DONE, libc::NLM_F_DUMP_INTR as u16, &[0; 4]);
        let mut dump = Dump::default();
        dump.parse(&chunk, 8080).unwrap();
        assert!(dump.interrupted);
    }

    /// A dump holding one listener of inode `inode`.
    fn dump_of(inode: u64, interrupted: bool) -> Dump {
        Dump {
            listeners: vec![Listener {
                ip: Ipv4Addr::LOCALHOST.into(),
                v6_only: false,
                id: inode,
            }],
            done: true,
            interrupted,
        }
    }

    /// One attribute: its length, its kind, then `value` padded to 4 bytes.
    fn attribute_of(kind: u16, value: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(((4 + value.len()) as u16).to_ne_bytes());
        bytes.extend(kind.to_ne_bytes());
        bytes.extend(value);
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        bytes
    }

    #[test]
    fn an_ipv6_listener_gives_its_address() {
        let found = listener(
            &message(Ipv6Addr::LOCALHOST.into(), TCP_LISTEN, 443, 9, None),
            443,
        )
        .unwrap()
        .unwrap();
        assert_eq!(found.ip, IpAddr::from(Ipv6Addr::LOCALHOST));
        assert_eq!(found.id, 9);
    }

    #[test]
    fn an_unknown_family_is_an_error() {
        let mut odd = message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 7, None);
        odd[0] = libc::AF_UNIX as u8;
        assert!(listener(&odd, 8080).is_err());
    }

    #[test]
    fn a_kernel_error_is_returned_with_its_code() {
        let chunk = framed(NLMSG_ERROR, 0, &(-libc::EACCES).to_ne_bytes());
        let error = Dump::default().parse(&chunk, 8080).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::EACCES));
    }

    #[test]
    fn a_header_too_short_or_too_long_is_an_error() {
        for length in [0u32, 8, 15] {
            let mut chunk = framed(NLMSG_DONE, 0, &[0; 4]);
            chunk[..4].copy_from_slice(&length.to_ne_bytes());
            assert!(Dump::default().parse(&chunk, 8080).is_err(), "{length}");
        }
        let mut chunk = framed(NLMSG_DONE, 0, &[0; 4]);
        chunk[..4].copy_from_slice(&64u32.to_ne_bytes());
        assert!(Dump::default().parse(&chunk, 8080).is_err());
    }

    #[test]
    fn a_dump_spans_several_reads() {
        let mut dump = Dump::default();
        let first = framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 1, None),
        );
        dump.parse(&first, 8080).unwrap();
        assert!(!dump.done);
        let mut second = framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv4Addr::UNSPECIFIED.into(), TCP_LISTEN, 8080, 2, None),
        );
        second.extend(framed(NLMSG_DONE, 0, &[0; 4]));
        dump.parse(&second, 8080).unwrap();
        assert!(dump.done);
        assert_eq!(dump.listeners.len(), 2);
    }

    #[test]
    fn nothing_after_done_is_read() {
        let mut chunk = framed(NLMSG_DONE, 0, &[0; 4]);
        chunk.extend(framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 1, None),
        ));
        let mut dump = Dump::default();
        dump.parse(&chunk, 8080).unwrap();
        assert!(dump.listeners.is_empty());
    }

    #[test]
    fn an_unknown_message_is_skipped_on_its_padded_length() {
        // A 5-byte body: the next message starts on the next 4-byte boundary.
        let mut chunk = framed(0x7f, 0, &[1, 2, 3, 4, 5]);
        chunk.extend(framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 8080, 3, None),
        ));
        chunk.extend(framed(NLMSG_DONE, 0, &[0; 4]));
        let mut dump = Dump::default();
        dump.parse(&chunk, 8080).unwrap();
        assert_eq!(dump.listeners.len(), 1);
        assert_eq!(dump.listeners[0].id, 3);
    }

    #[test]
    fn listeners_of_other_ports_are_left_out_of_the_dump() {
        let mut chunk = framed(
            SOCK_DIAG_BY_FAMILY,
            0,
            &message(Ipv4Addr::LOCALHOST.into(), TCP_LISTEN, 9090, 1, None),
        );
        chunk.extend(framed(NLMSG_DONE, 0, &[0; 4]));
        let mut dump = Dump::default();
        dump.parse(&chunk, 8080).unwrap();
        assert!(dump.listeners.is_empty());
    }

    #[test]
    fn an_attribute_is_found_among_others() {
        let mut attributes = attribute_of(1, &[9, 9, 9]);
        attributes.extend(attribute_of(INET_DIAG_SKV6ONLY, &[1]));
        assert_eq!(attribute(&attributes, INET_DIAG_SKV6ONLY), Some(&[1u8][..]));
        assert_eq!(attribute(&attributes, 2), None);
        assert_eq!(attribute(&[], INET_DIAG_SKV6ONLY), None);
    }

    #[test]
    fn the_flag_bits_of_an_attribute_kind_are_ignored() {
        let nested = attribute_of(INET_DIAG_SKV6ONLY | 0x8000, &[1]);
        assert_eq!(attribute(&nested, INET_DIAG_SKV6ONLY), Some(&[1u8][..]));
    }

    #[test]
    fn an_unreadable_attribute_reads_as_absent() {
        let mut short = attribute_of(INET_DIAG_SKV6ONLY, &[1]);
        short[..2].copy_from_slice(&3u16.to_ne_bytes());
        assert_eq!(attribute(&short, INET_DIAG_SKV6ONLY), None);
        let mut long = attribute_of(INET_DIAG_SKV6ONLY, &[1]);
        long[..2].copy_from_slice(&64u16.to_ne_bytes());
        assert_eq!(attribute(&long, INET_DIAG_SKV6ONLY), None);
        assert_eq!(attribute(&[5, 0], INET_DIAG_SKV6ONLY), None);
    }

    #[test]
    fn an_unreadable_v6_only_flag_counts_the_socket_for_ipv4_too() {
        let mut odd = message(Ipv6Addr::UNSPECIFIED.into(), TCP_LISTEN, 80, 1, Some(1));
        let at = DIAG_MESSAGE;
        odd[at..at + 2].copy_from_slice(&200u16.to_ne_bytes());
        assert!(!listener(&odd, 80).unwrap().unwrap().v6_only);
    }

    #[test]
    fn a_whole_dump_is_kept_at_once() {
        let calls = Cell::new(0);
        let found = complete_dump(|| {
            calls.set(calls.get() + 1);
            Ok(dump_of(5, false))
        })
        .unwrap();
        assert_eq!(calls.get(), 1);
        assert_eq!(found[0].id, 5);
    }

    #[test]
    fn an_interrupted_dump_is_asked_again() {
        let calls = Cell::new(0);
        let found = complete_dump(|| {
            calls.set(calls.get() + 1);
            Ok(dump_of(calls.get(), calls.get() < MAX_DUMPS as u64))
        })
        .unwrap();
        assert_eq!(calls.get(), MAX_DUMPS as u64);
        assert_eq!(found[0].id, MAX_DUMPS as u64);
    }

    #[test]
    fn a_dump_interrupted_every_time_is_an_error() {
        let calls = Cell::new(0);
        let error = complete_dump(|| {
            calls.set(calls.get() + 1);
            Ok(dump_of(1, true))
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert_eq!(calls.get(), MAX_DUMPS);
    }

    #[test]
    fn a_failed_read_stops_the_dump() {
        let calls = Cell::new(0);
        let error = complete_dump(|| {
            calls.set(calls.get() + 1);
            Err(io::Error::from_raw_os_error(libc::EPERM))
        })
        .unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::EPERM));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn no_ipv6_table_is_nothing_only_when_ipv6_is_off() {
        let missing = || Err(io::Error::from_raw_os_error(libc::ENOENT));
        assert!(ipv6_or_off(missing(), || false).unwrap().is_empty());
        assert!(ipv6_or_off(missing(), || true).is_err());
        let refused = Err(io::Error::from_raw_os_error(libc::EPERM));
        assert!(ipv6_or_off(refused, || false).is_err());
        let found = ipv6_or_off(Ok(dump_of(4, false).listeners), || {
            panic!("not asked when the kernel answered")
        });
        assert_eq!(found.unwrap()[0].id, 4);
    }

    #[test]
    fn a_socket_link_gives_its_inode_and_nothing_else_does() {
        assert_eq!(socket_inode(Path::new("socket:[424242]")), Some(424_242));
        assert_eq!(socket_inode(Path::new("pipe:[424242]")), None);
        assert_eq!(socket_inode(Path::new("socket:[abc]")), None);
        assert_eq!(socket_inode(Path::new("socket:[12")), None);
        assert_eq!(socket_inode(Path::new("/dev/null")), None);
        assert_eq!(socket_inode(Path::new("anon_inode:[eventfd]")), None);
    }

    #[test]
    fn a_message_of_a_bare_header_is_read() {
        let mut chunk = framed(0x7f, 0, &[]);
        assert_eq!(chunk.len(), HEADER);
        chunk.extend(framed(NLMSG_DONE, 0, &[0; 4]));
        let mut dump = Dump::default();
        dump.parse(&chunk, 8080).unwrap();
        assert!(dump.done);
    }

    #[test]
    fn an_attribute_with_an_empty_value_is_read_and_skipped() {
        let empty = attribute_of(INET_DIAG_SKV6ONLY, &[]);
        assert_eq!(attribute(&empty, INET_DIAG_SKV6ONLY), Some(&[][..]));
        let mut attributes = attribute_of(1, &[]);
        attributes.extend(attribute_of(INET_DIAG_SKV6ONLY, &[1]));
        assert_eq!(attribute(&attributes, INET_DIAG_SKV6ONLY), Some(&[1u8][..]));
    }

    #[test]
    fn the_last_attribute_may_end_the_data_exactly() {
        let mut attributes = attribute_of(1, &[9]);
        attributes.extend(attribute_of(INET_DIAG_SKV6ONLY, &[1, 0, 0, 0]));
        assert_eq!(
            attribute(&attributes, INET_DIAG_SKV6ONLY),
            Some(&[1u8, 0, 0, 0][..])
        );
    }

    #[test]
    fn an_unreadable_attribute_stops_the_search() {
        for length in [0u16, 1, 3] {
            let mut attributes = attribute_of(1, &[]);
            attributes[..2].copy_from_slice(&length.to_ne_bytes());
            attributes.extend(attribute_of(INET_DIAG_SKV6ONLY, &[1]));
            let found =
                within(move || attribute(&attributes, INET_DIAG_SKV6ONLY).map(<[u8]>::to_vec));
            assert_eq!(found, None, "{length}");
        }
    }

    #[test]
    fn a_failed_open_is_an_error() {
        assert!(owned_fd(-1).is_err());
    }

    /// Two UDP sockets on loopback, the first one able to receive.
    fn datagram_pair() -> (std::os::fd::OwnedFd, std::net::UdpSocket) {
        let receiving = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let sending = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        sending.connect(receiving.local_addr().unwrap()).unwrap();
        (receiving.into(), sending)
    }

    #[test]
    fn a_datagram_is_read_whole_or_refused_when_longer_than_the_buffer() {
        let (receiving, sending) = datagram_pair();
        let mut buffer = [0u8; 8];
        sending.send(&[1, 2, 3]).unwrap();
        assert_eq!(receive(&receiving, &mut buffer).unwrap(), [1, 2, 3]);
        sending.send(&[7; 9]).unwrap();
        let error = receive(&receiving, &mut buffer).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn a_failed_read_is_an_error_not_a_retry() {
        let (receiving, _sending) = datagram_pair();
        let socket = std::net::UdpSocket::from(receiving);
        socket.set_nonblocking(true).unwrap();
        let receiving = socket.into();
        let error =
            within(move || receive(&receiving, &mut [0u8; 8]).map(<[u8]>::to_vec)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn the_tree_asks_no_children_past_its_limit() {
        let asked = Cell::new(0);
        let deep = tree_from(
            1,
            bounded(|pid| {
                asked.set(asked.get() + 1);
                vec![pid + 1]
            }),
        );
        assert_eq!(deep.len(), MAX_TREE);
        assert_eq!(asked.get(), MAX_TREE - 1);
    }

    #[test]
    fn the_tree_holds_the_root_then_its_descendants() {
        let tree = tree_from(1, |pid| match pid {
            1 => vec![2, 3],
            2 => vec![4],
            _ => Vec::new(),
        });
        assert_eq!(tree, [1, 2, 3, 4]);
        assert_eq!(tree_from(9, |_| Vec::new()), [9]);
    }

    #[test]
    fn the_tree_stops_at_its_limit() {
        let wide = tree_from(
            1,
            bounded(|pid| {
                if pid == 1 {
                    (2..1000).collect()
                } else {
                    Vec::new()
                }
            }),
        );
        assert_eq!(wide.len(), MAX_TREE);
        assert_eq!(wide[0], 1);
        let deep = tree_from(1, bounded(|pid| vec![pid + 1]));
        assert_eq!(deep.len(), MAX_TREE);
        // A loop in what the system gives still ends.
        let looping = tree_from(1, bounded(|pid| vec![if pid == 1 { 2 } else { 1 }]));
        assert_eq!(looping.len(), MAX_TREE);
    }
}
