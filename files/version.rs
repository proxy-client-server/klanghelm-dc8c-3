//! Static build info for Klanghelm Dc8C 3.

pub const BUILD_VERSION: &str  = "v4.5.27";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "f3f51b0849c3";
pub const BUILD_TIMESTAMP: u64 = 1766667483;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Klanghelm Dc8C 3", BUILD_VERSION, BUILD_CHANNEL)
}
