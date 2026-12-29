//! A free local port, for a process Runique starts.
use std::net::{IpAddr, TcpListener};

/// A port the system says is free on `ip` right now, released at once: the
/// process Runique starts binds it a moment later.
pub(crate) fn free_port(ip: IpAddr) -> std::io::Result<u16> {
    Ok(TcpListener::bind((ip, 0))?.local_addr()?.port())
}
