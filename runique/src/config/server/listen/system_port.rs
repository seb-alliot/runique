//! The ports the system keeps for its own services: a site never takes one.
use crate::{errors::types::build_error::BuildError, translation::tf};

/// The ports of a web site: below 1024, and still open to one.
#[cfg(not(windows))]
const WEB_PORTS: [u16; 2] = [80, 443];

/// The first port any program may open, on Linux and macOS.
#[cfg(not(windows))]
const FIRST_FREE_PORT: u16 = 1024;

/// The TCP ports of the services that come with Windows, which reserves no
/// range. From "Service overview and network port requirements for Windows"
/// (Microsoft Learn), without the separate products (Exchange, SQL Server),
/// 80 and 443, nor 5000, which only the first versions of SSDP used.
#[cfg(windows)]
const SERVICE_PORTS: [u16; 43] = [
    7, 9, 13, 17, 19, 20, 21, 23, 25, 42, 53, 88, 110, 119, 135, 139, 389, 445, 464, 515, 554, 563,
    593, 636, 647, 1723, 1755, 1801, 2101, 2103, 2105, 2107, 2869, 3268, 3269, 3343, 3389, 5722,
    5985, 5986, 6600, 9389, 42424,
];

/// Refuses `port` when the system keeps it for itself, and 0, which names no
/// port.
pub(super) fn refuse_system_port(port: u16) -> Result<(), BuildError> {
    if port == 0 || is_system_port(port) {
        return Err(BuildError::validation(tf(
            runique_i18n::keys::framework::build::error::PORT_RESERVED,
            &[port],
        )));
    }
    Ok(())
}

#[cfg(not(windows))]
fn is_system_port(port: u16) -> bool {
    port < FIRST_FREE_PORT && !WEB_PORTS.contains(&port)
}

#[cfg(windows)]
fn is_system_port(port: u16) -> bool {
    SERVICE_PORTS.contains(&port)
}

#[cfg(test)]
#[path = "tests/system_port.rs"]
mod tests;
