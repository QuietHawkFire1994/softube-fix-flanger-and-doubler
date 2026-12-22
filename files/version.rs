//! Static build info for Softube Fix Flanger And Doubler.

pub const BUILD_VERSION: &str  = "v4.2.26";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "cbcab04f91a2";
pub const BUILD_TIMESTAMP: u64 = 1772627689;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Softube Fix Flanger And Doubler", BUILD_VERSION, BUILD_CHANNEL)
}
