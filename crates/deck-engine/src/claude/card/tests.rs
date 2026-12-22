use serde_json::json;

use super::*;

fn input(questions: Value) -> Value {
    json!({ "questions": questions })
}

fn one(multi: bool) -> Vec<Question> {
    questions(&input(json!([{
        "question": "Which colour?",
        "header": "Colour",
        "multiSelect": multi,
        "options": [
            {"label": "Blue", "description": "Calm"},
            {"label": "Red", "description": "Loud", "preview": "## Red"},
            {"label": "Green", "description": ""}
        ]
    }])))
}

#[test]
fn the_questions_are_read_with_their_options_and_previews() {
    let read = one(true);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].text, "Which colour?");
    assert!(read[0].multi);
    assert_eq!(read[0].options.len(), 3);
    assert_eq!(read[0].options[0].more(), Some("Calm"));
    assert_eq!(
        read[0].options[1].more(),
        Some("## Red"),
        "the preview first"
    );
    assert_eq!(read[0].options[2].more(), None);
    assert!(questions(&json!({})).is_empty());
    assert!(questions(&input(json!([{"question": " "}]))).is_empty());
}

#[test]
fn a_tool_call_is_told_by_its_command_its_file_or_its_input() {
    let bash = wants(
        "Bash",
        &json!({"command": " rm -rf build ", "description": "Clean"}),
    );
    assert_eq!((bash.text.as_str(), bash.shell), ("rm -rf build", true));
    let write = wants("Write", &json!({"file_path": r"E:\a\rm.txt"}));
    assert_eq!((write.text.as_str(), write.shell), (r"E:\a\rm.txt", false));
    let other = wants("WebFetch", &json!({"prompt": "x"}));
    assert_eq!(other.text, r#"{"prompt":"x"}"#);
    assert_eq!(wants("Tool", &Value::Null).text, "Tool");
    let long = wants("Tool", &json!({ "text": "x".repeat(900) }));
    assert_eq!(long.text.chars().count(), MOST_INPUT_CHARS + 1);
}
