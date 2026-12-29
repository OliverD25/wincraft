//! Reads the **labels** of docs/ui-map.md. Two tests use it: tests/ui_map.rs
//! and the unit tests of src/core/agent_coverage.

/// The bold labels of the map with their line numbers. A label followed by
/// ` (not ours)` is skipped.
pub fn labels(map: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (index, line) in map.lines().enumerate() {
        let mut rest = line;
        while let Some(start) = rest.find("**") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("**") else {
                break;
            };
            let label = &after[..end];
            rest = &after[end + 2..];
            if rest.starts_with(" (not ours)") || label.is_empty() {
                continue;
            }
            found.push((index + 1, normalize(label)));
        }
    }
    found
}

/// Turns `\u{2026}` escapes into the character and `...` into the ellipsis.
pub fn normalize(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("\\u{") {
        out.push_str(&rest[..at]);
        let after = &rest[at + 3..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[at..]);
            return out.replace("...", "\u{2026}");
        };
        match u32::from_str_radix(&after[..close], 16)
            .ok()
            .and_then(char::from_u32)
        {
            Some(ch) => out.push(ch),
            None => out.push_str(&rest[at..at + 3 + close + 1]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out.replace("...", "\u{2026}")
}
