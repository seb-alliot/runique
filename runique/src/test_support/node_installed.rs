/// Whether `node` runs here: the tests that start one are skipped without it.
pub(crate) fn node_installed() -> bool {
    std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}
