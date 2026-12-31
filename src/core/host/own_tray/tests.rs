use super::*;
use crate::core::plugin_tray::Badge;
use std::sync::Arc;

fn tray(tip: &str, badge: usize) -> OwnTray {
    OwnTray {
        icon: Arc::new(egui::IconData::default()),
        tip: tip.to_string(),
        badge: (badge > 0).then_some(Badge {
            number: badge,
            colour: [180, 95, 20],
        }),
    }
}

#[test]
fn an_icon_shows_only_while_its_plugin_is_on() {
    let a = tray("Fleet", 0);
    assert_eq!(step(None, Some(&a), true), Step::Add);
    assert_eq!(step(None, Some(&a), false), Step::Nothing);
    assert_eq!(step(Some(&a), Some(&a), false), Step::Remove);
    assert_eq!(step(Some(&a), None, true), Step::Remove);
    assert_eq!(step(None, None, true), Step::Nothing);
}

#[test]
fn the_same_icon_again_changes_nothing() {
    let a = tray("Fleet", 2);
    assert_eq!(step(Some(&a), Some(&tray("Fleet", 2)), true), Step::Nothing);
    assert_eq!(step(Some(&a), Some(&tray("Fleet", 3)), true), Step::Change);
    assert_eq!(step(Some(&a), Some(&tray("Other", 2)), true), Step::Change);
}

#[test]
fn plugin_icons_never_take_wincraft_s_own_id() {
    assert_eq!(id_for(0), 100);
    assert_eq!(id_for(7), 107);
    assert!(id_for(0) > 1);
}

#[test]
fn a_notice_from_before_the_icon_waits_and_only_the_newest_is_kept() {
    balloon("Fleet", "first");
    balloon("Fleet", "second");
    apply(|_| None);
    let waiting = WAITING.with(|cell| cell.borrow().clone());
    assert_eq!(waiting, Some(("Fleet".to_string(), "second".to_string())));
}
