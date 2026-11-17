//! Static build info for Arcserve Udp 10.

pub const BUILD_VERSION: &str  = "v3.3.3";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "decb99acd8da";
pub const BUILD_TIMESTAMP: u64 = 1745118329;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arcserve Udp 10", BUILD_VERSION, BUILD_CHANNEL)
}
