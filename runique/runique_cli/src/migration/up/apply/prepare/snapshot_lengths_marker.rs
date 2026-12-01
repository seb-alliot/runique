/// First line of every snapshot that records column lengths. A snapshot
/// without it predates them: its `None` lengths mean "unknown", not "none".
pub const SNAPSHOT_LENGTHS_MARKER: &str = "// runique: column lengths recorded";
