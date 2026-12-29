//! Whether the project enables `test-utils`, and only for its tests.

/// Where Cargo.toml turns `test-utils` on.
#[derive(Debug, PartialEq)]
pub(super) enum TestUtils {
    Missing,
    /// Only in `[dev-dependencies]`: test builds get it, release builds don't.
    DevOnly,
    /// In a section that reaches release builds (`[dependencies]`,
    /// `[workspace.dependencies]`, a `[features]` entry), even if it's also a dev one.
    Shipped,
}

/// Reads every `runique` entry of Cargo.toml (inline, dotted, or
/// `[…dependencies.runique]` table) and finds out where `test-utils` is enabled.
pub(super) fn test_utils_placement(cargo_toml: &str) -> TestUtils {
    // Each entry comes with whether it sits in a dev section.
    let mut entries: Vec<(bool, String)> = Vec::new();
    let mut section: Option<bool> = None;
    let mut table: Option<(bool, String)> = None;
    let mut inline: Option<(bool, String)> = None;
    let mut open_braces = 0i32;

    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if inline.is_none() && trimmed.starts_with('[') {
            entries.extend(table.take());
            section = dependency_section(trimmed, "dependencies");
            table =
                dependency_section(trimmed, "dependencies.runique").map(|dev| (dev, String::new()));
            continue;
        }
        if let Some((_, text)) = &mut table {
            text.push_str(trimmed);
            text.push('\n');
            continue;
        }
        if inline.is_none()
            && let Some(dev) = section
            && trimmed
                .strip_prefix("runique")
                .is_some_and(|rest| rest.trim_start().starts_with(['=', '.']))
        {
            inline = Some((dev, String::new()));
            open_braces = 0;
        }
        if let Some((_, text)) = &mut inline {
            text.push_str(trimmed);
            text.push('\n');
            open_braces += count(trimmed, '{') - count(trimmed, '}');
            if open_braces <= 0 {
                entries.extend(inline.take());
            }
        }
    }
    entries.extend(table);
    entries.extend(inline);

    let enables = |text: &String| text.contains("\"test-utils\"");
    // `[features] x = ["runique/test-utils"]` turns it on for the regular dependency.
    let from_features = cargo_toml.contains("\"runique/test-utils\"")
        || cargo_toml.contains("\"runique?/test-utils\"");
    if from_features || entries.iter().any(|(dev, text)| !dev && enables(text)) {
        TestUtils::Shipped
    } else if entries.iter().any(|(_, text)| enables(text)) {
        TestUtils::DevOnly
    } else {
        TestUtils::Missing
    }
}

/// For a `[…]` header ending in `suffix`: `Some(true)` for a dev section,
/// `Some(false)` for one that reaches release builds, `None` otherwise.
/// Build dependencies never end up in the binary, so they don't count.
fn dependency_section(header: &str, suffix: &str) -> Option<bool> {
    let name = header.strip_prefix('[')?.split(']').next()?;
    let prefix = name.strip_suffix(suffix)?;
    if !(prefix.is_empty() || prefix.ends_with(['.', '-'])) || prefix.ends_with("build-") {
        return None;
    }
    Some(prefix.ends_with("dev-"))
}

fn count(s: &str, c: char) -> i32 {
    i32::try_from(s.matches(c).count()).unwrap_or(i32::MAX)
}
