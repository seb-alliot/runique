use std::process::Command;

/// The platform this machine builds for, as `rustc` names it.
pub(super) fn host_triple() -> Option<String> {
    let output = Command::new("rustc").arg("-vV").output().ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    // `x86_64-unknown-linux-gnu`: an architecture, a vendor, a system.
    #[test]
    fn the_host_triple_is_the_one_rustc_names() {
        let triple = host_triple().expect("rustc names its host");
        assert!(triple.split('-').count() >= 3, "{triple}");
        assert!(!triple.contains(char::is_whitespace), "{triple}");
        // What `rustc` prints, read here without the function.
        let printed = Command::new("rustc").arg("-vV").output().unwrap();
        let printed = String::from_utf8_lossy(&printed.stdout).into_owned();
        assert!(printed.contains(&format!("host: {triple}\n")), "{printed}");
    }
}
