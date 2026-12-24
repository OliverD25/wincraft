use super::*;

fn new(tag: &str) -> New<'_> {
    New {
        tag,
        announced: false,
        hidden: false,
    }
}

const BOTH: &str = "WinCraft 0.36.0 and Fleet 0.18.0 are available. Click here to update both.";
const OWN: &str = "WinCraft 0.36.0 is available. Click here to update.";
const FLEET: &str = "Fleet 0.18.0 is available. Click here to update.";

#[test]
fn one_notice_names_what_is_new_and_not_hidden() {
    let (own, fleet) = (new("v0.36.0"), new("v0.18.0"));
    let told = |new: New<'static>| New {
        announced: true,
        ..new
    };
    let hidden = |new: New<'static>| New {
        hidden: true,
        ..new
    };
    use Click::{Both, Fleet, WinCraft};
    for (own, fleet, said) in [
        (None, None, None),
        (Some(own), Some(fleet), Some((BOTH, Both))),
        (Some(own), None, Some((OWN, WinCraft))),
        (None, Some(fleet), Some((FLEET, Fleet))),
        // One new thing is enough, and names the other that still waits.
        (Some(told(own)), Some(fleet), Some((BOTH, Both))),
        (Some(own), Some(told(fleet)), Some((BOTH, Both))),
        (Some(told(own)), Some(told(fleet)), None),
        (Some(told(own)), None, None),
        (None, Some(told(fleet)), None),
        (Some(hidden(own)), Some(fleet), Some((FLEET, Fleet))),
        (Some(own), Some(hidden(fleet)), Some((OWN, WinCraft))),
        (Some(hidden(own)), Some(told(fleet)), None),
        (Some(told(own)), Some(hidden(fleet)), None),
        (Some(hidden(own)), Some(hidden(fleet)), None),
    ] {
        let news = news(own, true, fleet, false);
        let found = news.as_ref().map(|news| (news.text.as_str(), news.click));
        assert_eq!(found, said, "{own:?} {fleet:?}");
        if let Some(news) = news {
            assert_eq!(news.names_fleet, news.text.contains("Fleet"));
        }
    }
}

#[test]
fn wincraft_never_speaks_alone_about_a_fleet_that_speaks_itself() {
    let (own, fleet) = (new("v0.36.0"), new("v0.18.0"));
    assert_eq!(news(None, true, Some(fleet), true), None);
    let told = New {
        announced: true,
        ..own
    };
    assert_eq!(news(Some(told), true, Some(fleet), true), None);
    let hidden = New {
        hidden: true,
        ..own
    };
    assert_eq!(news(Some(hidden), true, Some(fleet), true), None);
    let both = news(Some(own), true, Some(fleet), true).unwrap();
    assert_eq!(both.text, BOTH);
}

#[test]
fn a_wincraft_that_cannot_update_itself_offers_to_read() {
    let (own, fleet) = (new("v0.36.0"), new("v0.18.0"));
    let both = news(Some(own), false, Some(fleet), false).unwrap();
    assert_eq!(both.click, Click::Read);
    assert_eq!(
        both.text,
        "WinCraft 0.36.0 and Fleet 0.18.0 are available. Click here to read about them."
    );
    let alone = news(Some(own), false, None, false).unwrap();
    assert_eq!(
        (alone.text.as_str(), alone.click),
        (
            "WinCraft 0.36.0 is available. Click here to read about it.",
            Click::Read
        )
    );
    assert_eq!(
        news(None, false, Some(fleet), false).unwrap().click,
        Click::Fleet
    );
}

#[test]
fn the_versions_that_know_of_the_shared_notice() {
    for (version, speaks) in [
        ("0.35.2", false),
        ("0.36.0", true),
        ("0.36.1", true),
        ("1.0.0", true),
        ("", false),
        ("unknown", false),
    ] {
        assert_eq!(wincraft_speaks(version), speaks, "{version}");
    }
    assert!(fleet_speaks("0.17.0"));
    assert!(!fleet_speaks("0.17.1") && !fleet_speaks("0.18.0"));
}
