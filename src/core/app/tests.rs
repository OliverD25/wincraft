use super::*;
use crate::core::app::app;

/// Another app, so a name that forgets the value shows. It has only the
/// deck, as Fleet will.
pub(crate) static OTHER: App = App {
    name: "Other",
    list_name: "Other",
    id: "other",
    version: "3.2.1",
    build_date: "2020-01-01",
    exe: "other.exe",
    class_prefix: "Other",
    data_folder: "OtherData",
    install_folder: "OtherApp",
    env_prefix: "OTHER",
    update_repo: "someone/other",
    about: "Other is a test",
    site: "https://other.example",
    help: "https://other.example/help",
    window_icon: &[],
    icon_file: &[],
    has_palette: false,
    has_store: false,
    pre_releases: false,
    shortcut_note: "Something else",
    plugins: Some(&["fleet"]),
};

thread_local! {
    static PRETENDED: std::cell::Cell<Option<&'static App>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn pretended() -> Option<&'static App> {
    PRETENDED.with(|cell| cell.get())
}

/// Runs `work` as `app` on this thread, and as WinCraft again after it,
/// also when it panics.
pub(crate) fn as_app<T>(app: &'static App, work: impl FnOnce() -> T) -> T {
    struct Back;
    impl Drop for Back {
        fn drop(&mut self) {
            PRETENDED.with(|cell| cell.set(None));
        }
    }
    PRETENDED.with(|cell| cell.set(Some(app)));
    let _back = Back;
    work()
}

#[test]
fn the_app_is_set_once_and_a_second_one_is_refused() {
    let cell = OnceLock::new();
    set_in(&cell, &OTHER).unwrap();
    assert!(set_in(&cell, &crate::WINCRAFT).is_err());
    assert_eq!(cell.get().unwrap().name, "Other");
}

#[test]
fn without_a_set_a_test_is_wincraft() {
    assert_eq!(app().name, "WinCraft");
    assert_eq!(app().version, env!("CARGO_PKG_VERSION"));
}

#[test]
fn another_app_gets_names_of_its_own() {
    assert_eq!(OTHER.class("Host"), "OtherHost");
    assert_eq!(OTHER.local("SingleInstance"), r"Local\Other.SingleInstance");
    assert_eq!(OTHER.file("new.exe"), "other.new.exe");
    assert_eq!(OTHER.env("INSTANCE"), "OTHER_INSTANCE");
    assert_eq!(
        OTHER.repo_page("releases/latest"),
        "https://github.com/someone/other/releases/latest"
    );
    assert_eq!(OTHER.user_agent(), "Other/3.2.1");
}

#[test]
fn a_window_names_the_app_once() {
    assert_eq!(
        crate::WINCRAFT.title("Shortcut manager"),
        "WinCraft \u{b7} Shortcut manager"
    );
    assert_eq!(crate::WINCRAFT.title("WinCraft Chats"), "WinCraft Chats");
    assert_eq!(crate::FLEET.title("Fleet icon"), "Fleet icon");
    assert_eq!(crate::FLEET.title("Fleet"), "Fleet");
}

#[test]
fn fleet_is_the_deck_alone_and_wincraft_is_not() {
    assert_eq!(crate::FLEET.only_plugin(), Some("fleet"));
    assert_eq!(crate::WINCRAFT.only_plugin(), None);
}

#[test]
fn a_text_speaks_of_plugins_only_where_there_are_some() {
    let text = |app: &App| {
        app.either("WinCraft and its plugins", "WinCraft")
            .into_owned()
    };
    assert_eq!(text(&crate::WINCRAFT), "WinCraft and its plugins");
    assert_eq!(text(&crate::FLEET), "Fleet");
}

#[test]
fn a_test_can_be_another_app_for_a_while() {
    static CLASS: Name = Name::new(|app| app.class("Host"));
    as_app(&crate::FLEET, || {
        assert_eq!(app().name, "Fleet");
        assert_eq!(&*CLASS, "FleetHost");
    });
    assert_eq!(app().name, "WinCraft");
    assert_eq!(&*CLASS, "WinCraftHost");
}

#[test]
fn a_name_is_made_once_and_kept() {
    static HOST: Name = Name::new(|app| app.class("Host"));
    let first: &str = &HOST;
    assert_eq!(first, "WinCraftHost");
    let again: &str = &HOST;
    assert_eq!(first.as_ptr(), again.as_ptr());
}

#[test]
fn our_texts_name_the_app_they_are_in() {
    let text = "Run wincraft.exe to start WinCraft";
    assert_eq!(OTHER.words(text), "Run other.exe to start Other");
    let own = crate::WINCRAFT.words(text);
    assert!(matches!(own, Cow::Borrowed(same) if same == text));
}

#[test]
fn the_list_has_another_name_inside_wincraft() {
    let text = "Fleet asks WinCraft. Show Fleet's window";
    assert_eq!(
        crate::WINCRAFT.list_words(text),
        "WinCraft Chats asks WinCraft. Show WinCraft Chats' window"
    );
    assert_eq!(
        crate::FLEET.list_words(text),
        "Fleet asks Fleet. Show Fleet's window"
    );
    assert_eq!(
        OTHER.list_words(text),
        "Other asks Other. Show Other's window"
    );
    let label = crate::WINCRAFT.list_label("Open Fleet");
    assert_eq!(label, "Open WinCraft Chats");
    let again = crate::WINCRAFT.list_label("Open Fleet");
    assert_eq!(label.as_ptr(), again.as_ptr(), "made once");
    assert_eq!(crate::FLEET.list_label("Open Fleet"), "Open Fleet");
}

#[test]
fn an_app_has_all_plugins_or_the_ones_it_names() {
    assert!(crate::WINCRAFT.has_plugin("fleet") && crate::WINCRAFT.has_plugin("anything"));
    assert!(OTHER.has_plugin("fleet"));
    assert!(!OTHER.has_plugin("window_deck"));
}
