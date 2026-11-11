//! Static build info for Lindell Audio 902 De Esser.

pub const BUILD_VERSION: &str  = "v1.3.5";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "30e9f5ee90a3";
pub const BUILD_TIMESTAMP: u64 = 1735402126;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Lindell Audio 902 De Esser", BUILD_VERSION, BUILD_CHANNEL)
}
