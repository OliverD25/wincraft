//! Small helpers for the files an agent tool writes.

/// Notepad and Windows PowerShell 5 write UTF-8 with a byte order mark, which
/// serde_json rejects as "expected value at line 1 column 1".
pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}
