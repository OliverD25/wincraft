use super::*;

fn question(text: &str, multi: bool, options: &[&str]) -> Question {
    Question {
        text: text.into(),
        header: String::new(),
        multi,
        options: options
            .iter()
            .map(|label| Opt {
                label: label.to_string(),
                ..Opt::default()
            })
            .collect(),
    }
}

fn one(multi: bool) -> Vec<Question> {
    vec![question("Which colour?", multi, &["Blue", "Red", "Green"])]
}

fn three() -> Vec<Question> {
    vec![
        question("First?", false, &["A", "B"]),
        question("Second?", true, &["X", "Y"]),
        question("Third?", false, &["P", "Q"]),
    ]
}

fn sent(done: Done) -> Vec<(String, String)> {
    match done {
        Done::Reply(Reply::Answers { answers }) => answers,
        other => panic!("not sent: {other:?}"),
    }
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
        sent(form.go_on()),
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
        sent(form.go_on()),
        vec![("Which colour?".into(), "Purple".into())]
    );

    let mut multi = Form::new(one(true), true);
    multi.click_option(0);
    multi.click_other();
    for c in "  Teal ".chars() {
        multi.type_char(c);
    }
    assert_eq!(
        sent(multi.go_on()),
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
    assert_eq!(form.go_on(), Done::Nothing);
    assert_eq!(form.step_label().as_deref(), Some("3 of 3"));
    assert_eq!(form.next_label(), Some("Send all"));
    form.back();
    assert_eq!(form.step, 1);
    assert_eq!(form.go_on(), Done::Nothing);
    assert_eq!(
        form.click_option(0),
        Done::Nothing,
        "the last pick waits for Send all"
    );
    assert_eq!(
        sent(form.go_on()),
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
    assert_eq!(form.key(Key::Enter), Done::Reply(Reply::PASS));
    let no_button = Form::new(one(false), false);
    assert!(!no_button.stops().contains(&Focus::InApp));
}

#[test]
fn an_option_shows_its_preview_first_and_no_blank_words() {
    let option = |description: &str, preview: Option<&str>| Opt {
        label: "Red".into(),
        description: description.into(),
        preview: preview.map(str::to_string),
    };
    assert_eq!(option("Loud", Some("## Red")).more(), Some("## Red"));
    assert_eq!(option("Calm", Some(" ")).more(), Some("Calm"));
    assert_eq!(option("", None).more(), None);
}
