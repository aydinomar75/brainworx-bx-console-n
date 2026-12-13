//! Static build info for Brainworx Bx Console N.

pub const BUILD_VERSION: &str  = "v3.6.13";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "5a4c49b7d3ea";
pub const BUILD_TIMESTAMP: u64 = 1770851638;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Brainworx Bx Console N", BUILD_VERSION, BUILD_CHANNEL)
}
