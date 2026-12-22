use super::parse::{self, Tokens};
use super::prices;
use super::state::FileState;
use super::tally;
use crate::time::Slot;

const USAGE: &str = "{\"input_tokens\":2,\"cache_creation_input_tokens\":100,\"cache_read_input_tokens\":1000,\"output_tokens\":50,\"cache_creation\":{\"ephemeral_1h_input_tokens\":100,\"ephemeral_5m_input_tokens\":0},\"iterations\":[{\"input_tokens\":2}]}";

fn line(id: &str, model: &str, stamp: &str, usage: &str) -> String {
    format!(
        "{{\"parentUuid\":\"p\",\"isSidechain\":false,\"message\":{{\"model\":\"{model}\",\"id\":\"{id}\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"hi \\\"usage\\\":{{}}\"}}],\"usage\":{usage}}},\"type\":\"assistant\",\"uuid\":\"u\",\"timestamp\":\"{stamp}\"}}\n"
    )
}

fn utc(at_ms: u64) -> Slot {
    (
        (at_ms / 86_400_000) as i32,
        ((at_ms / 3_600_000) % 24) as u8,
    )
}

#[test]
fn a_usage_line_is_read_and_other_lines_are_not() {
    let text = line(
        "msg_1",
        "claude-opus-5-5",
        "2026-11-18T10:30:00.000Z",
        USAGE,
    );
    let reply = parse::reply(&text).expect("a reply");
    assert_eq!(reply.id.as_deref(), Some("msg_1"));
    assert_eq!(reply.model, "claude-opus-5-5");
    assert_eq!(
        reply.tokens,
        Tokens {
            input: 2,
            output: 50,
            read: 1000,
            write: 100,
            write_1h: 100
        }
    );
    assert_eq!(utc(reply.at_ms).1, 10);
    // A user line with a subagent's usage in its tool result is no reply.
    let user = "{\"type\":\"user\",\"message\":{\"role\":\"user\"},\"toolUseResult\":{\"usage\":{\"input_tokens\":5}},\"timestamp\":\"2026-11-18T10:30:00.000Z\"}";
    assert_eq!(parse::reply(user), None);
    assert_eq!(parse::reply("{\"type\":\"user\"}"), None);
    // A broken line is skipped.
    let broken = &text[..text.len() / 2 + 40];
    assert_eq!(parse::reply(broken), None);
    let zero = line(
        "msg_2",
        "<synthetic>",
        "2026-11-18T10:30:00.000Z",
        "{\"input_tokens\":0,\"output_tokens\":0}",
    );
    assert_eq!(parse::reply(&zero), None);
}

#[test]
fn a_reply_split_over_lines_counts_once() {
    let mut state = FileState::default();
    let text = line("msg_1", "claude-opus-5-5", "2026-11-18T10:00:00Z", USAGE);
    let reply = parse::reply(&text).unwrap();
    state.count(&reply, utc(reply.at_ms));
    state.count(&reply, utc(reply.at_ms));
    assert_eq!(state.buckets[0].tokens.output, 50);
}

#[test]
fn a_reply_written_again_later_in_the_file_counts_once() {
    let mut state = FileState::default();
    let at = |id: &str, stamp: &str| parse::reply(&line(id, "claude-opus-5-5", stamp, USAGE));
    let first = at("msg_1", "2026-11-18T10:00:00Z").unwrap();
    let second = at("msg_2", "2026-11-18T10:05:00Z").unwrap();
    let third = at("msg_3", "2026-11-18T10:09:00Z").unwrap();
    for reply in [&first, &second, &first, &third] {
        state.count(reply, utc(reply.at_ms));
    }
    assert_eq!(state.buckets[0].tokens.output, 150);
}

#[test]
fn days_outside_the_span_are_left_out() {
    let mut state = FileState {
        session: "s".into(),
        ..FileState::default()
    };
    let reply = parse::reply(&line(
        "msg_1",
        "claude-opus-5-5",
        "2026-11-10T10:00:00Z",
        USAGE,
    ))
    .unwrap();
    state.count(&reply, (100, 10));
    let reply = parse::reply(&line(
        "msg_2",
        "claude-opus-5-5",
        "2026-11-18T10:00:00Z",
        USAGE,
    ))
    .unwrap();
    state.count(&reply, (108, 10));
    let week = tally::span(std::iter::once(&state), 102, 108);
    assert_eq!(week.tokens.output, 50);
    assert_eq!(week.days.len(), 7);
    assert_eq!(week.days.last().map(|d| d.0), Some(108));
    state.drop_before(101);
    assert_eq!(state.buckets.len(), 1);
}

#[test]
fn tokens_are_weighed_by_model_price_and_unknown_models_fall_back() {
    let tokens = Tokens {
        input: 1_000_000,
        output: 1_000_000,
        read: 1_000_000,
        write: 2_000_000,
        write_1h: 1_000_000,
    };
    // Opus 5.5: 4 + 20 + 0.20 + 5 (5-minute writes) + 8 (1-hour writes).
    assert!((tokens.weight("claude-opus-5-5") - 37.2).abs() < 1e-9);
    assert!((tokens.weight("claude-opus-5-5[1m]") - 37.2).abs() < 1e-9);
    // Opus 5 is not Opus 5.5.
    assert!((tokens.weight("claude-opus-5") - (5.0 + 25.0 + 0.5 + 6.25 + 10.0)).abs() < 1e-9);
    assert_eq!(prices::known("claude-new-9"), None);
    assert!((tokens.weight("claude-new-9") - tokens.weight("claude-sonnet-5-5")).abs() < 1e-9);
    assert!(prices::known("claude-haiku-4-5-20251001").is_some());
}

#[test]
fn a_later_version_is_not_priced_as_the_one_its_id_starts_with() {
    let opus = prices::known("claude-opus-5-6").expect("in the table");
    assert_eq!(
        (opus.input, opus.output, opus.cache_read),
        (4.0, 20.0, 0.20)
    );
    let sonnet = prices::known("claude-sonnet-5-6[1m]").expect("in the table");
    assert_eq!(
        (sonnet.input, sonnet.output, sonnet.cache_read),
        (2.0, 10.0, 0.10)
    );
    for later in ["claude-opus-5-7", "claude-opus-5-60", "claude-sonnet-5-6-x"] {
        assert_eq!(prices::known(later), None, "{later}");
    }
    assert_eq!(prices::long_prompt("claude-haiku-5-5", 100_001), 5);
    assert_eq!(prices::long_prompt("claude-haiku-5-5", 100_000), 1);
    assert_eq!(prices::long_prompt("claude-opus-5-6", 900_000), 1);
}

#[test]
fn context_now_is_the_last_replys_input_and_cache() {
    let mut state = FileState::default();
    let early = parse::reply(&line(
        "msg_1",
        "claude-opus-5-5",
        "2026-11-18T10:00:00Z",
        "{\"input_tokens\":1,\"cache_read_input_tokens\":10,\"output_tokens\":5}",
    ))
    .unwrap();
    let late = parse::reply(&line(
        "msg_2",
        "claude-opus-5-5",
        "2026-11-18T11:00:00Z",
        USAGE,
    ))
    .unwrap();
    state.count(&late, utc(late.at_ms));
    state.count(&early, utc(early.at_ms));
    assert_eq!(state.context.map(|c| c.1), Some(2 + 1000 + 100));
}
