//! The output of cargo, one test per block, in color.
use std::io::{Read, Write};

/// How cargo opens each test's line, and what ends that opening part.
const HEADER_PREFIX: &[u8] = b"test runique_test::";
const HEADER_END: &[u8] = b" ... ";
/// A soft orange (256-color palette): easy on the eyes on a dark terminal,
/// and apart from the cyan step numbers of the trace underneath.
pub(super) const TEST_NAME_COLOR: &str = "\x1b[38;5;215m";

/// Copies cargo's output as it comes, adding a blank line after each test's
/// `ok`/`FAILED` so tests don't run into each other, and showing each test's
/// name without the `runique_test::` every one of them shares (in color when
/// `color` is set). Byte by byte rather than line by line: cargo only ends a
/// test's `test … ...` line once the test is done, so waiting for full lines
/// would hide which test is running.
pub(super) fn forward_spaced(
    mut from: impl Read,
    to: &mut impl Write,
    color: bool,
) -> std::io::Result<()> {
    let mut buf = [0u8; 4096];
    let mut line = Vec::new();
    let mut out = Vec::new();
    // While the line so far could still be a test's opening, it's held back
    // (it sits in `line`) so it can be rewritten once complete.
    let mut holding = false;
    loop {
        let read = from.read(&mut buf)?;
        if read == 0 {
            if holding {
                to.write_all(&line)?;
            }
            return to.flush();
        }
        for &byte in &buf[..read] {
            if byte == b'\n' {
                if holding {
                    out.extend_from_slice(&line);
                    holding = false;
                }
                out.push(byte);
                if is_result_line(&String::from_utf8_lossy(&line)) {
                    out.push(b'\n');
                }
                line.clear();
                continue;
            }
            line.push(byte);
            if line.len() == 1 {
                holding = byte == HEADER_PREFIX[0];
            }
            if !holding {
                out.push(byte);
            } else if line.starts_with(HEADER_PREFIX) && line.ends_with(HEADER_END) {
                out.extend_from_slice(&test_header(&line, color));
                holding = false;
            } else if !HEADER_PREFIX.starts_with(&line) && !line.starts_with(HEADER_PREFIX) {
                out.extend_from_slice(&line);
                holding = false;
            }
        }
        to.write_all(&out)?;
        to.flush()?;
        out.clear();
    }
}

/// `test runique_test::blog::add ... ` becomes `test blog::add ... `, with the
/// name in color. Only called on a line that starts and ends that way.
fn test_header(line: &[u8], color: bool) -> Vec<u8> {
    let name = &line[HEADER_PREFIX.len()..line.len() - HEADER_END.len()];
    let mut header = b"test ".to_vec();
    if color {
        header.extend_from_slice(TEST_NAME_COLOR.as_bytes());
    }
    header.extend_from_slice(name);
    if color {
        header.extend_from_slice(b"\x1b[0m");
    }
    header.extend_from_slice(HEADER_END);
    header
}

/// A test's verdict line: `ok`/`FAILED` on its own (after a test's output) or
/// at the end of `test … ...` (for a test that printed nothing).
pub(super) fn is_result_line(line: &str) -> bool {
    let line = strip_ansi(line);
    let line = line.trim();
    matches!(line, "ok" | "FAILED")
        || (line.starts_with("test ") && (line.ends_with(" ok") || line.ends_with(" FAILED")))
}

/// Removes terminal color codes (`ESC [ … letter`), which wrap `ok` when colors are on.
fn strip_ansi(s: &str) -> String {
    let mut plain = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for code in chars.by_ref() {
                if code.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    plain
}
