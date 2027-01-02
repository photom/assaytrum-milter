//! Networks, and the lists of them that an operator sets.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The addresses with the same prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Network {
    address: IpAddr,
    /// The bits of the prefix.
    length: u32,
}

/// Why a text isn't a [`Network`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidNetwork {
    /// Its address isn't one.
    Address,
    /// Its address is an IPv4 address in the form of IPv6.
    Ipv4InIpv6,
    /// Its prefix length isn't a whole number from 0 to `limit`.
    Length {
        /// The bits of the address.
        limit: u32,
    },
    /// Some bits after the prefix aren't zero.
    HostBits,
}

impl Display for InvalidNetwork {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            InvalidNetwork::Address => formatter.write_str("it has no valid IP address"),
            InvalidNetwork::Ipv4InIpv6 => {
                formatter.write_str("it has an IPv4 address in the form of IPv6")
            }
            InvalidNetwork::Length { limit } => write!(
                formatter,
                "its prefix length isn't a whole number from 0 to {limit}"
            ),
            InvalidNetwork::HostBits => {
                formatter.write_str("some bits after its prefix aren't zero")
            }
        }
    }
}

impl Error for InvalidNetwork {}

impl Network {
    /// Reads an address such as `192.0.2.7`, or one with a prefix length such
    /// as `192.0.2.0/24`.
    pub fn new(text: &str) -> Result<Network, InvalidNetwork> {
        let (address, length) = match text.split_once('/') {
            Some((address, length)) => (address, Some(length)),
            None => (text, None),
        };
        let Ok(address) = address.parse::<IpAddr>() else {
            return Err(InvalidNetwork::Address);
        };
        if address != address.to_canonical() {
            return Err(InvalidNetwork::Ipv4InIpv6);
        }
        let limit = match address {
            IpAddr::V4(_) => Ipv4Addr::BITS,
            IpAddr::V6(_) => Ipv6Addr::BITS,
        };
        let length = match length {
            Some(text) => read_length(text, limit)?,
            None => limit,
        };
        if address != first_bits(address, length) {
            return Err(InvalidNetwork::HostBits);
        }
        Ok(Network { address, length })
    }

    fn contains(&self, address: IpAddr) -> bool {
        self.address == first_bits(address, self.length)
    }
}

/// The address with zeros after its first `length` bits.
fn first_bits(address: IpAddr, length: u32) -> IpAddr {
    match address {
        IpAddr::V4(address) => {
            let mask = u32::MAX.unbounded_shl(Ipv4Addr::BITS.saturating_sub(length));
            IpAddr::V4(Ipv4Addr::from_bits(address.to_bits() & mask))
        }
        IpAddr::V6(address) => {
            let mask = u128::MAX.unbounded_shl(Ipv6Addr::BITS.saturating_sub(length));
            IpAddr::V6(Ipv6Addr::from_bits(address.to_bits() & mask))
        }
    }
}

/// Reads the prefix length of an address with `limit` bits. It has digits
/// alone, without a zero before the others.
fn read_length(text: &str, limit: u32) -> Result<u32, InvalidNetwork> {
    match text.parse::<u32>() {
        Ok(length) if length <= limit && length.to_string() == text => Ok(length),
        Ok(_) | Err(_) => Err(InvalidNetwork::Length { limit }),
    }
}

/// A list of networks.
#[derive(Debug, Clone, Default)]
pub struct Networks(Vec<Network>);

impl Networks {
    /// Adds `network` to the list.
    pub fn insert(&mut self, network: Network) {
        self.0.push(network);
    }

    /// Whether one of the networks has `address`. An IPv4 address in the form of
    /// IPv6 counts as the IPv4 address.
    pub fn contain(&self, address: IpAddr) -> bool {
        let address = address.to_canonical();
        for network in &self.0 {
            if network.contains(address) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{InvalidNetwork, Network, Networks};

    #[test]
    fn verifier_073_reads_a_network() {
        let valid = [
            "192.0.2.0/24",
            "192.0.2.7",
            "192.0.2.7/32",
            "0.0.0.0/0",
            "2001:db8::/32",
            "::1/128",
            "::/0",
        ];
        for text in valid {
            assert!(Network::new(text).is_ok(), "{text}");
        }
        let (ipv4, ipv6) = (
            InvalidNetwork::Length { limit: 32 },
            InvalidNetwork::Length { limit: 128 },
        );
        for (text, error) in [
            ("192.0.2", InvalidNetwork::Address),
            ("192.0.2.0/", ipv4),
            ("192.0.2.0/33", ipv4),
            ("192.0.2.0/+24", ipv4),
            ("192.0.2.0/024", ipv4),
            ("2001:db8::/129", ipv6),
            ("::ffff:192.0.2.0/120", InvalidNetwork::Ipv4InIpv6),
            ("192.0.2.1/24", InvalidNetwork::HostBits),
            ("2001:db8::1/32", InvalidNetwork::HostBits),
        ] {
            assert_eq!(Network::new(text), Err(error), "{text}");
        }
    }

    #[test]
    fn verifier_073_says_what_is_wrong() {
        for (text, message) in [
            ("void.test", "it has no valid IP address"),
            (
                "::ffff:192.0.2.1",
                "it has an IPv4 address in the form of IPv6",
            ),
            (
                "::/129",
                "its prefix length isn't a whole number from 0 to 128",
            ),
            ("192.0.2.1/31", "some bits after its prefix aren't zero"),
        ] {
            assert_eq!(Network::new(text).unwrap_err().to_string(), message);
        }
    }

    /// Checks which of these addresses are in a list of these networks.
    #[track_caller]
    fn check(networks: &[&str], inside: &[&str], outside: &[&str]) {
        let mut list = Networks::default();
        for network in networks {
            list.insert(Network::new(network).unwrap());
        }
        for (addresses, expected) in [(inside, true), (outside, false)] {
            for address in addresses {
                assert_eq!(
                    list.contain(address.parse().unwrap()),
                    expected,
                    "{address}"
                );
            }
        }
    }

    #[test]
    fn verifier_074_finds_an_address_in_a_list() {
        let networks = ["192.0.2.0/25", "198.51.100.7", "2001:db8::/33"];
        let inside = [
            "192.0.2.0",
            "192.0.2.127",
            "198.51.100.7",
            "2001:db8::",
            "2001:db8:7fff::1",
        ];
        let outside = ["192.0.2.128", "198.51.100.6", "2001:db8:8000::"];
        check(&networks, &inside, &outside);
        let (ipv4, ipv6) = (["0.0.0.0", "255.255.255.255"], ["::1", "ffff::"]);
        check(&["0.0.0.0/0"], &ipv4, &ipv6);
        check(&["::/0"], &ipv6, &ipv4);
    }

    #[test]
    fn verifier_075_finds_an_ipv4_address_in_the_form_of_ipv6() {
        let address = ["::ffff:192.0.2.1"];
        check(&["192.0.2.0/24"], &address, &[]);
        check(&["::/0"], &[], &address);
    }
}
