//! Static build info for Torguard Business.

pub const BUILD_VERSION: &str  = "v2.3.0";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "c13f1e4a4940";
pub const BUILD_TIMESTAMP: u64 = 1785082601;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Torguard Business", BUILD_VERSION, BUILD_CHANNEL)
}
