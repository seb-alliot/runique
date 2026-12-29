//! Keys of `framework.subprocess`.
pub mod log {
    pub const BODY_TOO_LARGE: &str = "framework.subprocess.log.body_too_large";
    pub const CSRF_HEADER_REQUIRED: &str = "framework.subprocess.log.csrf_header_required";
    pub const EXITED: &str = "framework.subprocess.log.exited";
    pub const GAVE_UP: &str = "framework.subprocess.log.gave_up";
    pub const HEADERS_DROPPED: &str = "framework.subprocess.log.headers_dropped";
    pub const KILLED_AT_STOP: &str = "framework.subprocess.log.killed_at_stop";
    pub const NOT_OWNED: &str = "framework.subprocess.log.not_owned";
    pub const RESTARTING: &str = "framework.subprocess.log.restarting";
    pub const SPAWN_FAILED: &str = "framework.subprocess.log.spawn_failed";
    pub const STARTED: &str = "framework.subprocess.log.started";
    pub const TIMEOUT: &str = "framework.subprocess.log.timeout";
    pub const UNREACHABLE: &str = "framework.subprocess.log.unreachable";
}
