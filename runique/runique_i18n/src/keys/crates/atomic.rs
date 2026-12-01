//! Keys of `crates.atomic`.
pub mod error {
    pub const CHANGED: &str = "crates.atomic.error.changed";
    pub const DUPLICATE: &str = "crates.atomic.error.duplicate";
    pub const GONE: &str = "crates.atomic.error.gone";
    pub const IN_THE_WAY: &str = "crates.atomic.error.in_the_way";
    pub const JOURNAL_FORGED: &str = "crates.atomic.error.journal_forged";
    pub const LEAVES_JOURNAL: &str = "crates.atomic.error.leaves_journal";
    pub const MOVED_OUT: &str = "crates.atomic.error.moved_out";
    pub const NO_JOURNAL: &str = "crates.atomic.error.no_journal";
    pub const NOT_A_FILE: &str = "crates.atomic.error.not_a_file";
    pub const NOT_CREATED: &str = "crates.atomic.error.not_created";
    pub const OUTSIDE_JOURNAL: &str = "crates.atomic.error.outside_journal";
    pub const RESERVED_NAME: &str = "crates.atomic.error.reserved_name";
    pub const STRANGER: &str = "crates.atomic.error.stranger";
    pub const STRAY_BACKUP: &str = "crates.atomic.error.stray_backup";
    pub const UNFINISHED: &str = "crates.atomic.error.unfinished";
    pub const WRONG_STEP: &str = "crates.atomic.error.wrong_step";
}
