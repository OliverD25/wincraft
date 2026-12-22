//! What every reader of a Claude Code transcript needs of one line.

/// A copy of an earlier message that Claude Code keeps for its API
/// requests: `{"type":"api-request-blob","sessionId":..,"hash":..,
/// "message":..}`, seen from 2026-11 on. It has no time, and what it
/// holds happened before, so no reader may take its tool calls or task
/// ids as new. Only the line's head is looked at: the copied message
/// comes after it.
pub fn is_request_copy(line: &str) -> bool {
    let mut end = line.len().min(COPY_HEAD);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    line[..end].contains("\"type\":\"api-request-blob\"")
}

/// How much of a line's start holds its top-level type.
pub const COPY_HEAD: usize = 200;
