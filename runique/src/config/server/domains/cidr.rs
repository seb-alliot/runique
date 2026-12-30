//! A range of IP addresses, written `address/prefix`.
use std::{net::IpAddr, str::FromStr};

use serde::{Deserialize, Serialize};

/// A range of addresses whose prefix fits its family: at most 32 for IPv4,
/// 128 for IPv6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "(IpAddr, u8)", into = "(IpAddr, u8)")]
pub struct Cidr {
    network: IpAddr,
    prefix: u8,
}

impl Cidr {
    /// The range of the addresses sharing the first `prefix` bits of
    /// `network`; `None` when the family has fewer bits.
    pub const fn new(network: IpAddr, prefix: u8) -> Option<Self> {
        let bits = match network {
            IpAddr::V4(_) => 32,
            IpAddr::V6(_) => 128,
        };
        if prefix > bits {
            return None;
        }
        Some(Self { network, prefix })
    }

    /// `true` if `ip` is in the range. An address of the other family never is.
    pub fn contains(&self, ip: &IpAddr) -> bool {
        // Bits that differ, pushed out of the word when they are past the
        // prefix; a shift of the whole word (`/0`) leaves none.
        match (self.network, ip) {
            (IpAddr::V4(network), IpAddr::V4(ip)) => {
                let differ = network.to_bits() ^ ip.to_bits();
                differ.checked_shr(32 - u32::from(self.prefix)).unwrap_or(0) == 0
            }
            (IpAddr::V6(network), IpAddr::V6(ip)) => {
                let differ = network.to_bits() ^ ip.to_bits();
                differ
                    .checked_shr(128 - u32::from(self.prefix))
                    .unwrap_or(0)
                    == 0
            }
            _ => false,
        }
    }

    /// `true` for a `/0`: every address of the family.
    pub(crate) fn is_everything(&self) -> bool {
        self.prefix == 0
    }
}

/// The value isn't `address/prefix`, or the prefix is longer than the address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a range of IP addresses")]
pub struct InvalidCidr;

impl FromStr for Cidr {
    type Err = InvalidCidr;

    fn from_str(range: &str) -> Result<Self, InvalidCidr> {
        let (network, prefix) = range.split_once('/').ok_or(InvalidCidr)?;
        let network = network.trim().parse().map_err(|_| InvalidCidr)?;
        let prefix = prefix.trim().parse().map_err(|_| InvalidCidr)?;
        Self::new(network, prefix).ok_or(InvalidCidr)
    }
}

impl TryFrom<(IpAddr, u8)> for Cidr {
    type Error = InvalidCidr;

    fn try_from((network, prefix): (IpAddr, u8)) -> Result<Self, InvalidCidr> {
        Self::new(network, prefix).ok_or(InvalidCidr)
    }
}

impl From<Cidr> for (IpAddr, u8) {
    fn from(range: Cidr) -> Self {
        (range.network, range.prefix)
    }
}

#[cfg(test)]
#[path = "tests/cidr.rs"]
mod tests;
