use std::collections::HashSet;
use std::net::IpAddr;

/// IP allowlist / blocklist filter.
#[derive(Debug, Clone, Default)]
pub struct IpFilter {
    allowlist: HashSet<IpAddr>,
    blocklist: HashSet<IpAddr>,
}

impl IpFilter {
    pub fn new(allowlist: impl IntoIterator<Item = IpAddr>, blocklist: impl IntoIterator<Item = IpAddr>) -> Self {
        Self {
            allowlist: allowlist.into_iter().collect(),
            blocklist: blocklist.into_iter().collect(),
        }
    }

    /// Returns `true` if `ip` is permitted.
    pub fn is_allowed(&self, ip: IpAddr) -> bool {
        if self.blocklist.contains(&ip) {
            return false;
        }
        if !self.allowlist.is_empty() && !self.allowlist.contains(&ip) {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocklist_denies_ip() {
        let blocked: IpAddr = "10.0.0.5".parse().unwrap();
        let other: IpAddr = "10.0.0.6".parse().unwrap();
        let filter = IpFilter::new([], [blocked]);
        assert!(!filter.is_allowed(blocked));
        assert!(filter.is_allowed(other));
    }

    #[test]
    fn allowlist_restricts_to_listed_ips() {
        let allowed: IpAddr = "192.168.1.1".parse().unwrap();
        let other: IpAddr = "192.168.1.2".parse().unwrap();
        let filter = IpFilter::new([allowed], []);
        assert!(filter.is_allowed(allowed));
        assert!(!filter.is_allowed(other));
    }
}
