//! Secure notes and cards: what is kept, the rows, and the copies. Every
//! card number and code here is made up.

use super::*;

const VAULT: &str = r#"[
  {"id":"card-1","type":3,"name":"Travel card","folderId":"f-1","notes":null,
   "card":{"cardholderName":"Ann Example","brand":"Visa","number":"4111 1111 1111 4242",
           "expMonth":"3","expYear":"2029","code":"987"}},
  {"id":"note-1","type":2,"name":"Wifi","folderId":null,"notes":"router purple-otter",
   "secureNote":{"type":0}},
  {"id":"login-1","type":1,"name":"Old forum","notes":"recovery words",
   "login":{"username":"ann","password":null,"uris":[]}},
  {"id":"login-2","type":1,"name":"Shop","notes":"order 55","folderId":"gone",
   "login":{"username":"ann","password":"pw","uris":[]}},
  {"id":"id-1","type":4,"name":"Me","identity":{"ssn":"123-45-6789"}}
]"#;

const FOLDERS: &str = r#"[{"object":"folder","id":"f-1","name":"Travel"},
  {"object":"folder","id":null,"name":"No Folder"}]"#;

const CARD: &str = r#"{"id":"card-1","type":3,"name":"Travel card",
  "card":{"cardholderName":"Ann Example","brand":"Visa","number":"4111111111114242",
          "expMonth":"3","expYear":"2029","code":"987"}}"#;

/// Never kept in memory or put in a row.
const CARD_SECRETS: [&str; 5] = ["4111", "1111 1111", "987", "Ann Example", "123-45-6789"];

fn vault_cli(args: &[&str]) -> Result<Output, RunError> {
    match args {
        ["status"] => out(true, r#"{"status":"locked"}"#, ""),
        ["unlock", ..] => out(true, "S3SSI0NKEY==\n", ""),
        ["list", "items"] => out(true, VAULT, ""),
        ["list", "folders"] => out(true, FOLDERS, ""),
        ["get", "item", "card-1"] => out(true, CARD, ""),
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

fn find(handle: &Handle, id: &str) -> Item {
    let vault = lock(handle);
    vault
        .items
        .iter()
        .find(|item| item.id == id)
        .unwrap()
        .clone()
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

#[test]
fn notes_cards_and_folders_are_read_and_identities_skipped() {
    let (handle, bw) = unlocked_vault();
    let runs: Vec<Vec<String>> = bw.runs().into_iter().map(|(args, _)| args).collect();
    assert_eq!(runs[2], ["list", "folders"]);
    let vault = lock(&handle);
    let names: Vec<&str> = vault.items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["Old forum", "Shop", "Travel card", "Wifi"]);
    drop(vault);

    let card = find(&handle, "card-1");
    assert_eq!(card.kind, Kind::Card);
    assert_eq!(card.folder, "Travel");
    assert_eq!(
        card.card,
        Some(card::Brief {
            brand: "Visa".to_string(),
            last4: "4242".to_string(),
        })
    );
    let note = find(&handle, "note-1");
    assert_eq!(note.kind, Kind::Note);
    assert_eq!(note.notes.expose(), "router purple-otter");
    assert_eq!(note.folder, "");
    let forum = find(&handle, "login-1");
    assert!(!forum.password && forum.kind == Kind::Login);
    assert!(find(&handle, "login-2").password);
    assert_eq!(find(&handle, "login-2").folder, "", "an unknown folder id");

    let kept = format!("{:?}", lock(&handle).items);
    for secret in CARD_SECRETS {
        assert!(!kept.contains(secret), "{secret} was kept");
    }
}

#[test]
fn a_vault_without_folders_still_loads() {
    let (handle, _) = unlocked();
    assert_eq!(lock(&handle).phase, Phase::Ready);
    assert!(lock(&handle)
        .items
        .iter()
        .all(|item| item.folder.is_empty()));
}

#[test]
fn a_card_row_shows_brand_and_last_four_and_copies_on_demand() {
    let (handle, _) = unlocked_vault();
    let row = rows::item_row(&find(&handle, "card-1"), 0);
    assert_eq!(
        row.subtitle,
        "Visa \u{b7} \u{2022}\u{2022}\u{2022}\u{2022} 4242"
    );
    assert_eq!(row.enter.as_ref().unwrap().label, "Copy card number");
    assert_eq!(
        command(row.enter.as_ref()),
        Some(Command::Card(Fetch::CardNumber, "card-1".into()))
    );
    assert_eq!(
        labels(&row),
        ["Copy expiry", "Copy security code", "Copy cardholder name",]
    );
    assert_eq!(
        command(row.show.as_ref()),
        Some(Command::Show("card-1".into()))
    );
    assert_eq!(
        command(row.more.get(1)),
        Some(Command::Card(Fetch::CardCode, "card-1".into()))
    );
    assert!(row.shift_enter.is_none() && row.ctrl_enter.is_none());
    let printed = format!("{row:?}");
    for secret in CARD_SECRETS {
        assert!(!printed.contains(secret), "{secret} is in the row");
    }
    let bare = card::Brief::default().line();
    assert_eq!(bare, "Card");
}

#[test]
fn a_note_row_copies_its_text_and_a_login_without_password_its_notes() {
    let (handle, _) = unlocked_vault();
    let note = rows::item_row(&find(&handle, "note-1"), 0);
    assert_eq!(note.subtitle, "Secure note");
    assert_eq!(note.enter.as_ref().unwrap().label, "Copy notes");
    assert_eq!(
        command(note.enter.as_ref()),
        Some(Command::Notes("note-1".into()))
    );
    assert!(labels(&note).is_empty());
    assert_eq!(
        command(note.show.as_ref()),
        Some(Command::Show("note-1".into()))
    );
    assert!(
        !format!("{note:?}").contains("purple"),
        "no note text in the row"
    );

    let forum = rows::item_row(&find(&handle, "login-1"), 0);
    assert_eq!(forum.enter.as_ref().unwrap().label, "Copy notes");
    assert!(labels(&forum).is_empty());
    assert_eq!(forum.show.as_ref().unwrap().label, "Show");
    assert_eq!(forum.shift_enter.as_ref().unwrap().label, "Copy username");

    let shop = rows::item_row(&find(&handle, "login-2"), 0);
    assert_eq!(shop.enter.as_ref().unwrap().label, "Copy password");
    assert_eq!(labels(&shop), ["Copy notes"]);
    assert_eq!(shop.show.as_ref().unwrap().label, "Show");

    let plain = rows::item_row(&example(), 0);
    assert!(plain.more.is_empty(), "no notes, nothing more");
    assert!(plain.show.is_none(), "no notes, nothing to show");
}

#[test]
fn card_fields_are_read_with_get_item_and_never_as_arguments() {
    let (handle, bw) = unlocked_vault();
    let read = |what| work::fetch(&handle, &bw, what, "card-1").unwrap();
    assert_eq!(read(Fetch::CardNumber).expose(), "4111111111114242");
    assert_eq!(read(Fetch::CardExpiry).expose(), "03/2029");
    assert_eq!(read(Fetch::CardCode).expose(), "987");
    assert_eq!(read(Fetch::CardName).expose(), "Ann Example");
    let (args, env) = bw.runs().pop().unwrap();
    assert_eq!(args, ["get", "item", "card-1"]);
    assert_eq!(env[0].0, SESSION_ENV);
    assert!(work::fetch(&handle, &bw, Fetch::CardCode, "note-1").is_err());
    assert_eq!(
        work::fetch(&handle, &bw, Fetch::Notes, "note-1")
            .unwrap()
            .expose(),
        "router purple-otter"
    );
    assert!(lock(&handle)
        .items
        .iter()
        .all(|item| !format!("{item:?}").contains("4111")));
}

#[test]
fn expiry_reads_short_months_and_years() {
    assert_eq!(card::expiry("1", "27"), "01/2027");
    assert_eq!(card::expiry("12", "2030"), "12/2030");
    assert_eq!(card::expiry("", "2030"), "");
    assert!(card::full(b"{\"login\":{}}").is_none());
}

#[test]
fn copying_notes_goes_to_the_host_thread_as_a_secret() {
    let (handle, _) = unlocked_vault();
    let mut search = VaultSearch {
        handle: handle.clone(),
        start: no_start,
    };
    let context = crate::search::test_context();
    let reply = search.act(&Command::Notes("note-1".into()).text(), &context);
    assert_eq!(reply, Reply::Hide);
    let vault = lock(&handle);
    match vault.copies.as_slice() {
        [Clip::Secret(Fetch::Notes, text)] => assert_eq!(text.expose(), "router purple-otter"),
        other => panic!("unexpected copies: {other:?}"),
    }
    assert_eq!(
        copied_line(Fetch::CardNumber, 30),
        "Card number copied. WinCraft clears it in 30 seconds."
    );
    assert_eq!(
        copied_line(Fetch::Notes, 30),
        "Notes copied. WinCraft clears it in 30 seconds."
    );
}

#[test]
fn new_commands_read_back_what_they_write() {
    for command in [
        Command::Notes("a-1".into()),
        Command::Card(Fetch::CardNumber, "a-1".into()),
        Command::Card(Fetch::CardExpiry, "a-1".into()),
        Command::Card(Fetch::CardCode, "a-1".into()),
        Command::Card(Fetch::CardName, "a-1".into()),
        Command::Show("a-1".into()),
    ] {
        assert_eq!(Command::parse(&command.text()), Some(command));
    }
    assert_eq!(Command::parse("card-pin:a-1"), None);
}

#[test]
fn show_reads_every_card_field_then_a_lock_closes_it() {
    let (handle, bw) = unlocked_vault();
    let shown = work::shown(&handle, &bw, "card-1").unwrap();
    assert_eq!(shown.name, "Travel card");
    let fields: Vec<(Fetch, &str)> = shown
        .fields
        .iter()
        .map(|(what, text)| (*what, text.expose()))
        .collect();
    assert_eq!(
        fields,
        [
            (Fetch::CardNumber, "4111111111114242"),
            (Fetch::CardExpiry, "03/2029"),
            (Fetch::CardCode, "987"),
            (Fetch::CardName, "Ann Example"),
        ]
    );
    let generation = lock(&handle).generation();
    assert!(lock(&handle).keep_shown(shown, generation));
    assert!(!format!("{:?}", lock(&handle).shown).contains("4111"));
    lock(&handle).forget();
    assert!(lock(&handle).shown.is_none(), "a lock closes the window");

    let (handle, bw) = unlocked_vault();
    let note = work::shown(&handle, &bw, "note-1").unwrap();
    assert_eq!(note.fields.len(), 1);
    assert_eq!(note.fields[0].0, Fetch::Notes);
    let stale = lock(&handle).generation();
    lock(&handle).forget();
    assert!(!lock(&handle).keep_shown(note, stale), "a lock came first");
    assert!(work::shown(&handle, &bw, "card-1").is_err());
}

#[test]
fn show_and_card_copies_run_on_a_job() {
    let (handle, _) = unlocked_vault();
    let mut search = VaultSearch {
        handle,
        start: record,
    };
    let context = crate::search::test_context();
    for command in [
        Command::Show("card-1".into()),
        Command::Card(Fetch::CardCode, "card-1".into()),
    ] {
        assert_eq!(search.act(&command.text(), &context), Reply::Hide);
    }
    let started = STARTED.lock().unwrap().clone();
    assert!(started.contains(&"show card-1".to_string()));
    assert!(started.contains(&"copy CardCode card-1".to_string()));
}

static STARTED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn record(_: Handle, job: Job) {
    let line = match job {
        Job::Show(id) => format!("show {id}"),
        Job::Copy(what, id) => format!("copy {what:?} {id}"),
        _ => "other".to_string(),
    };
    STARTED.lock().unwrap().push(line);
}
