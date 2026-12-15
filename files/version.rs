//! Static build info for Corel Corelcad 2025.

pub const BUILD_VERSION: &str  = "v2.2.20";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "85526e91bfc6";
pub const BUILD_TIMESTAMP: u64 = 1796479078;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Corel Corelcad 2025", BUILD_VERSION, BUILD_CHANNEL)
}
