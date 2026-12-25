//! Which addresses may be opened: the public web only, never this PC or its network.

use std::net::IpAddr;
use url::{Host, Url};

/// Whether `link`, as written, names a place on the public web.
pub fn named_public(link: &str) -> bool {
    let Ok(url) = Url::parse(link) else { return false };
    match url.host() {
        Some(Host::Domain(name)) => {
            let name = name.trim_end_matches('.');
            name != "localhost" && !name.ends_with(".localhost")
        }
        Some(Host::Ipv4(ip)) => public(ip.into()),
        Some(Host::Ipv6(ip)) => public(ip.into()),
        None => false,
    }
}

/// As [`named_public`], and the name does not lead to this PC or its network either. A name
/// that cannot be looked up passes: the download then fails on its own.
pub fn leads_public(link: &str) -> bool {
    named_public(link)
        && Url::parse(link)
            .ok()
            .and_then(|url| url.socket_addrs(|| None).ok())
            .is_none_or(|found| found.iter().all(|address| public(address.ip())))
}

fn public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let [first, second, ..] = ip.octets();
            // 100.64.0.0/10 is shared address space, which private networks use.
            !(first == 0 || (first == 100 && second & 0xc0 == 64) || ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_broadcast())
        }
        IpAddr::V6(ip) => !(ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local()),
    }
}
