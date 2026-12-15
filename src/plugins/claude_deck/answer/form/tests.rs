use super::*;

fn input(questions: Value) -> Value {
    serde_json::json!({ "questions": questions })
}

fn one(multi: bool) -> Vec<Question> {
    questions(&input(serde_json::json!([{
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

fn three() -> Vec<Question> {
    questions(&input(serde_json::json!([
        {"question": "First?", "options": [{"label": "A"}, {"label": "B"}]},
        {"question": "Second?", "multiSelect": true, "options": [{"label": "X"}, {"label": "Y"}]},
        {"question": "Third?", "options": [{"label": "P"}, {"label": "Q"}]}
    ])))
}

fn sent(done: Done) -> Vec<(String, String)> {
    match done {
        Done::Reply(Reply::Answers { answers }) => answers,
        other => panic!("not sent: {other:?}"),
    }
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
    assert!(questions(&serde_json::json!({})).is_empty());
    assert!(questions(&input(serde_json::json!([{"question": " "}]))).is_empty());
}

#[test]
fn one_question_with_one_choice_sends_on_the_click() {
    let mut form = Form::new(one(false), true);
    assert_eq!(form.next_label(), None, "no Send button: the click sends");
    assert_eq!(
        sent(form.click_option(1)),
        vec![("Which colour?".into(), "Red".into())]
    );
}

#[test]
fn ticks_join_their_labels_and_need_send() {
    let mut form = Form::new(one(true), true);
    assert_eq!(form.next_label(), Some("Send"));
    assert!(!form.can_next());
    assert_eq!(form.click_option(2), Done::Nothing);
    assert_eq!(form.click_option(0), Done::Nothing);
    assert_eq!(
        form.click_option(2),
        Done::Nothing,
        "a second click unticks"
    );
    assert_eq!(form.click_option(1), Done::Nothing);
    assert_eq!(
        sent(form.next()),
        vec![("Which colour?".into(), "Blue, Red".into())]
    );
}

#[test]
fn other_words_are_the_answer_or_join_the_ticks() {
    let mut form = Form::new(one(false), true);
    form.click_option(0);
    let mut form = Form::new(one(false), true);
    form.click_other();
    assert_eq!(form.next_label(), Some("Send"));
    assert!(!form.can_next(), "no words yet");
    for c in "Purple".chars() {
        form.type_char(c);
    }
    form.backspace();
    form.type_char('e');
    assert_eq!(
        sent(form.next()),
        vec![("Which colour?".into(), "Purple".into())]
    );

    let mut multi = Form::new(one(true), true);
    multi.click_option(0);
    multi.click_other();
    for c in "  Teal ".chars() {
        multi.type_char(c);
    }
    assert_eq!(
        sent(multi.next()),
        vec![("Which colour?".into(), "Blue, Teal".into())]
    );
}

#[test]
fn several_questions_go_in_steps_and_are_sent_all_at_once() {
    let mut form = Form::new(three(), true);
    assert_eq!(form.step_label().as_deref(), Some("1 of 3"));
    assert_eq!(form.next_label(), Some("Next"));
    assert_eq!(form.click_option(1), Done::Nothing, "a pick moves on");
    assert_eq!(form.step_label().as_deref(), Some("2 of 3"));
    assert!(!form.can_next());
    form.click_option(0);
    form.click_option(1);
    assert_eq!(form.next(), Done::Nothing);
    assert_eq!(form.step_label().as_deref(), Some("3 of 3"));
    assert_eq!(form.next_label(), Some("Send all"));
    form.back();
    assert_eq!(form.step, 1);
    assert_eq!(form.next(), Done::Nothing);
    assert_eq!(
        form.click_option(0),
        Done::Nothing,
        "the last pick waits for Send all"
    );
    assert_eq!(
        sent(form.next()),
        vec![
            ("First?".into(), "B".into()),
            ("Second?".into(), "X, Y".into()),
            ("Third?".into(), "P".into()),
        ]
    );
}

#[test]
fn the_keyboard_picks_ticks_types_and_sends() {
    let mut form = Form::new(one(true), true);
    assert_eq!(form.key(Key::Digit(2)), Done::Nothing);
    form.key(Key::Tab);
    assert_eq!(form.focus, Focus::Option(2));
    form.key(Key::Space);
    assert_eq!(form.picks[0].chosen, vec![1, 2]);
    assert_eq!(
        sent(form.key(Key::Enter)),
        vec![("Which colour?".into(), "Red, Green".into())]
    );

    let mut form = Form::new(one(false), true);
    assert_eq!(
        form.key(Key::Digit(4)),
        Done::Nothing,
        "the number after the options is Other"
    );
    assert_eq!(form.focus, Focus::Other);
    form.key(Key::Char('N'));
    form.key(Key::Digit(1));
    form.key(Key::Space);
    form.key(Key::Char('x'));
    form.key(Key::Backspace);
    assert_eq!(form.picks[0].other, "N1 ");
    assert_eq!(
        sent(form.key(Key::Enter)),
        vec![("Which colour?".into(), "N1".into())]
    );

    let mut form = Form::new(one(false), true);
    form.key(Key::Char('h'));
    assert_eq!(form.focus, Focus::Other, "a letter starts your own words");
    assert_eq!(form.picks[0].other, "h");

    let mut form = Form::new(one(false), true);
    form.key(Key::Down);
    form.key(Key::Down);
    assert_eq!(
        sent(form.key(Key::Enter)),
        vec![("Which colour?".into(), "Red".into())],
        "Enter on a choice sends it"
    );

    let mut form = Form::new(one(false), true);
    form.key(Key::BackTab);
    assert_eq!(form.focus, Focus::InApp);
    assert_eq!(form.key(Key::Enter), Done::Reply(Reply::Pass));
    let no_button = Form::new(one(false), false);
    assert!(!no_button.stops().contains(&Focus::InApp));
}

#[test]
fn window_keys_turn_into_card_keys_once() {
    assert_eq!(from_vk(0x31, false), Some(Key::Digit(1)));
    assert_eq!(from_vk(0x31, true), None, "Shift+1 comes as '!'");
    assert_eq!(from_vk(0x63, false), Some(Key::Digit(3)), "the number pad");
    assert_eq!(from_vk(0x09, true), Some(Key::BackTab));
    assert_eq!(from_vk(0x0D, false), Some(Key::Enter));
    assert_eq!(from_vk(0x41, false), None, "letters come as characters");
    assert_eq!(from_vk(VK_ESCAPE, false), None);
    assert_eq!(from_char('a'), Some(Key::Char('a')));
    assert_eq!(from_char('!'), Some(Key::Char('!')));
    assert_eq!(from_char('1'), None, "the digit came as a key");
    assert_eq!(from_char(' '), None);
    assert_eq!(from_char('\r'), None);
}
