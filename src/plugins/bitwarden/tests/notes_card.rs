//! Cards kept in the notes of logins and secure notes: the rows, the
//! copies and the Show window. Every card number here is made up.

use super::*;

const VAULT: &str = r#"[
  {"id":"login-c","type":1,"name":"RDE_privat_7275",
   "notes":"4111 1111 1111 1111\n12/27\nCVV 123",
   "login":{"username":null,"password":null,"uris":[]}},
  {"id":"login-p","type":1,"name":"Bank site",
   "notes":"spare card 4242-4242-4242-4242",
   "login":{"username":"ann","password":"pw","uris":[{"uri":"https://bank.example"}]}},
  {"id":"note-c","type":2,"name":"Travel card","folderId":null,
   "notes":"5555 5555 5555 4444\nexp 03/2029\nName: Ann Example","secureNote":{"type":0}},
  {"id":"note-p","type":2,"name":"Wifi","notes":"router 1234","secureNote":{"type":0}}
]"#;

fn vault_cli(args: &[&str]) -> Result<Output, RunError> {
    match args {
        ["status"] => out(true, r#"{"status":"locked"}"#, ""),
        ["unlock", ..] => out(true, "S3SSI0NKEY==\n", ""),
        ["list", "items"] => out(true, VAULT, ""),
        ["list", "folders"] => out(true, "[]", ""),
        _ => out(false, "", "Not found."),
    }
}

fn unlocked_vault() -> (Handle, Fake) {
    let handle = Vault::new_handle();
    let bw = Fake::new(vault_cli);
    lock(&handle).password_box = Some(PasswordBox::default());
    work::unlock(&handle, &bw, Secret::new("right".to_string()));
    (handle, bw)
}

fn row(handle: &Handle, id: &str) -> crate::search::ResultItem {
    let vault = lock(handle);
    let item = vault.items.iter().find(|item| item.id == id).unwrap();
    rows::item_row(item, 1)
}

fn command(choice: Option<&crate::search::Choice>) -> Option<Command> {
    match &choice?.action {
        Action::Provider { command, .. } => Command::parse(command),
        _ => None,
    }
}

fn labels(row: &crate::search::ResultItem) -> Vec<&str> {
    row.more
        .iter()
        .map(|choice| choice.label.as_str())
        .collect()
}

fn no_full_number(row: &crate::search::ResultItem) {
    let text = format!("{} {} {:?}", row.title, row.subtitle, row.more);
    for secret in [
        "4111 1111",
        "4111111111",
        "4242-4242",
        "5555 5555",
        "123\"",
        "12/27",
    ] {
        assert!(!text.contains(secret), "{secret} in {text}");
    }
}

#[test]
fn a_login_kept_for_a_card_in_its_notes_copies_the_number_on_enter() {
    let (handle, _) = unlocked_vault();
    let row = row(&handle, "login-c");
    assert_eq!(
        row.subtitle,
        "Card in notes \u{b7} \u{2022}\u{2022}\u{2022}\u{2022} 1111"
    );
    assert_eq!(
        command(row.enter.as_ref()),
        Some(Command::NotesCard(Fetch::CardNumber, "login-c".into()))
    );
    assert_eq!(row.enter.as_ref().unwrap().label, rows::COPY_CARD_NUMBER);
    assert_eq!(
        labels(&row),
        [rows::COPY_EXPIRY, rows::COPY_CODE, rows::COPY_NOTES,]
    );
    assert_eq!(
        command(row.more.get(1)),
        Some(Command::NotesCard(Fetch::CardCode, "login-c".into()))
    );
    assert_eq!(row.show.as_ref().unwrap().label, rows::SHOW);
    no_full_number(&row);
}

#[test]
fn a_login_with_a_password_keeps_it_on_enter() {
    let (handle, _) = unlocked_vault();
    let row = row(&handle, "login-p");
    assert_eq!(
        row.subtitle,
        "ann \u{b7} bank.example \u{b7} Card in notes \u{b7} \u{2022}\u{2022}\u{2022}\u{2022} 4242"
    );
    assert_eq!(
        command(row.enter.as_ref()),
        Some(Command::Password("login-p".into()))
    );
    assert_eq!(labels(&row), [rows::COPY_CARD_NUMBER, rows::COPY_NOTES]);
    assert_eq!(row.show.as_ref().unwrap().label, rows::SHOW);
    no_full_number(&row);
}

#[test]
fn a_secure_note_with_a_card_copies_the_number_on_enter() {
    let (handle, _) = unlocked_vault();
    let row = row(&handle, "note-c");
    assert_eq!(
        row.subtitle,
        "Secure note \u{b7} Card in notes \u{b7} \u{2022}\u{2022}\u{2022}\u{2022} 4444"
    );
    assert_eq!(
        command(row.enter.as_ref()),
        Some(Command::NotesCard(Fetch::CardNumber, "note-c".into()))
    );
    assert_eq!(
        labels(&row),
        [rows::COPY_EXPIRY, rows::COPY_HOLDER, rows::COPY_NOTES,]
    );
    assert_eq!(row.show.as_ref().unwrap().label, rows::SHOW);
    no_full_number(&row);
    let plain = self::row(&handle, "note-p");
    assert_eq!(plain.subtitle, "Secure note");
    assert_eq!(
        command(plain.enter.as_ref()),
        Some(Command::Notes("note-p".into()))
    );
}

#[test]
fn copying_a_field_reads_the_notes_and_goes_to_the_host_thread() {
    let (handle, bw) = unlocked_vault();
    let mut search = VaultSearch {
        handle: handle.clone(),
        start: no_start,
    };
    let context = crate::search::test_context();
    for what in [Fetch::CardNumber, Fetch::CardExpiry, Fetch::CardCode] {
        let reply = search.act(&Command::NotesCard(what, "login-c".into()).text(), &context);
        assert_eq!(reply, Reply::Hide);
    }
    let copied: Vec<(Fetch, String)> = lock(&handle)
        .copies
        .iter()
        .map(|clip| match clip {
            Clip::Secret(what, text) => (*what, text.expose().to_string()),
            Clip::Plain(_) => panic!("a card field is a secret"),
        })
        .collect();
    assert_eq!(
        copied,
        [
            (Fetch::CardNumber, "4111111111111111".to_string()),
            (Fetch::CardExpiry, "12/2027".to_string()),
            (Fetch::CardCode, "123".to_string()),
        ]
    );
    assert!(
        bw.runs().iter().all(|(args, _)| args[0] != "get"),
        "notes are read from memory"
    );

    let reply = search.act(
        &Command::NotesCard(Fetch::CardName, "login-c".into()).text(),
        &context,
    );
    assert_eq!(reply, Reply::Hide);
    let notices = lock(&handle).notices.clone();
    assert_eq!(
        notices,
        ["WinCraft could not copy the cardholder name: Bitwarden has no cardholder name for this item."]
    );
}

#[test]
fn show_lists_the_found_fields_then_the_notes() {
    let (handle, bw) = unlocked_vault();
    let shown = work::shown(&handle, &bw, "note-c").unwrap();
    let fields: Vec<(Fetch, &str)> = shown
        .fields
        .iter()
        .map(|(what, text)| (*what, text.expose()))
        .collect();
    assert_eq!(
        fields,
        [
            (Fetch::CardNumber, "5555555555554444"),
            (Fetch::CardExpiry, "03/2029"),
            (Fetch::CardName, "Ann Example"),
            (
                Fetch::Notes,
                "5555 5555 5555 4444\nexp 03/2029\nName: Ann Example"
            ),
        ]
    );
}

#[test]
fn notes_card_commands_read_back_what_they_write() {
    for what in [
        Fetch::CardNumber,
        Fetch::CardExpiry,
        Fetch::CardCode,
        Fetch::CardName,
    ] {
        let command = Command::NotesCard(what, "a-1".into());
        assert_eq!(Command::parse(&command.text()), Some(command));
    }
    assert_eq!(
        Command::NotesCard(Fetch::CardCode, "a-1".into()).text(),
        "notes-card-code:a-1"
    );
    assert_eq!(Command::parse("notes-card-pin:a-1"), None);
}
