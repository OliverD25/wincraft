//! One notice for a new WinCraft and a new Fleet: how the two apps come to
//! it. `core::update_news` decides what it says.

use super::*;
use crate::core::app::App;
use crate::core::other_app;
use crate::core::update_news::{self as words, Click, New};

/// WinCraft's own newest version is asked for again before a notice about
/// Fleet when its last check is older than this.
const FRESH_FOR: u64 = 10 * 60;

/// What the host remembers for that notice.
#[derive(Default)]
pub(super) struct FleetNews {
    /// Fleet said that it found a new version, and no notice followed yet.
    told: bool,
    /// WinCraft's own new version that no notice named yet.
    own: Option<String>,
    /// Fleet's newest release is being asked for.
    asking: bool,
    /// The newest release tag of Fleet that WinCraft was told by GitHub, and
    /// when, in unix seconds.
    found: Option<(String, u64)>,
}

impl FleetNews {
    pub(super) fn found(&mut self, tag: &str, now: u64) {
        self.found = Some((tag.to_string(), now));
    }

    /// "Update all" did what a notice would offer.
    pub(super) fn handled(&mut self) {
        self.told = false;
        self.own = None;
    }
}

/// WinCraft, for Fleet: the app that has Fleet's plugin among its tools.
pub(super) fn wincraft_app() -> Option<&'static App> {
    app().only_plugin().and_then(other_app::with_tool)
}

impl Host {
    /// What WinCraft knows of Fleet's newest version beside Fleet's own
    /// check: what GitHub told it, and what a notice named before a restart.
    pub(super) fn known_of_fleet(&self) -> Vec<(String, u64)> {
        let named = &self.config.updates.announced_other;
        let named = (!named.is_empty()).then(|| (named.clone(), 0));
        self.all
            .news
            .found
            .clone()
            .into_iter()
            .chain(named)
            .collect()
    }

    /// The check found the new version `tag`. True when another notice says
    /// it than the one of this app alone.
    pub(super) fn shares_news(&mut self, tag: &str) -> bool {
        if app().only_plugin().is_some() {
            return self.leaves_news_to_wincraft();
        }
        self.look_at_the_other_update();
        if self.other_update.is_none() {
            return false;
        }
        self.all.news.own = Some(tag.to_string());
        // Fleet read GitHub a moment ago when it told of its news.
        if !self.all.news.told && self.ask_for_fleet() {
            return true;
        }
        self.say_news();
        true
    }

    /// Fleet: a WinCraft that runs now and is new enough says it.
    fn leaves_news_to_wincraft(&mut self) -> bool {
        let version = self.all.world.wincraft();
        if !version.as_deref().is_some_and(words::wincraft_speaks) {
            return false;
        }
        // WinCraft reads what was found from the config file.
        self.save_config();
        let told = self.all.world.tell_wincraft();
        if told {
            log::info!("update notice: left to WinCraft");
        }
        told
    }

    /// Asks GitHub once for Fleet's newest release. False when it may not be
    /// asked now.
    fn ask_for_fleet(&mut self) -> bool {
        if self.all.news.asking {
            return true;
        }
        let now = update::now_secs();
        if !self.all.world.allowed() {
            return false;
        }
        let Some(use_api) = self.updates.ask_by(false, now) else {
            return false;
        };
        if use_api {
            self.updates.api_budget.spend(now);
        }
        self.all.news.asking = self.all.world.look_up_fleet(use_api, self.tell_all());
        self.all.news.asking
    }

    pub(super) fn fleet_newest(&mut self, lookup: github::Lookup) {
        let now = update::now_secs();
        self.all.news.asking = false;
        self.updates.learn_limit(lookup.limited, now);
        match lookup.result {
            Ok(Some(release)) => {
                log::info!("update check: the newest Fleet is {}", release.tag);
                self.all.news.found(&release.tag, now);
            }
            Ok(None) => {}
            Err(err) => log::info!("the check for a newer Fleet failed: {err}"),
        }
        self.look_at_the_other_update();
        self.say_news();
    }

    /// Fleet found a new version and leaves the notice to this WinCraft.
    pub(super) fn fleet_has_news(&mut self) {
        log::info!("Fleet found a new version and leaves the notice to WinCraft");
        self.look_at_the_other_update();
        self.all.news.told = true;
        if self.updates.checking || self.all.news.asking {
            return;
        }
        let last = self.updates.last_try.max(self.config.updates.last_check);
        let fresh = update::now_secs().abs_diff(last) < FRESH_FOR;
        if !fresh && self.config.updates.check_daily && update::automatic_checks_allowed() {
            self.check_for_updates(false);
            if self.updates.checking {
                return;
            }
        }
        self.say_news();
    }

    /// WinCraft's own check ended: Fleet's news waited for it.
    pub(super) fn news_after_a_check(&mut self) {
        if self.all.news.told && !self.all.news.asking {
            self.say_news();
        }
    }

    /// The notice for everything new, unless a run of "Update all" installs
    /// it at this moment.
    fn say_news(&mut self) {
        let own_news = self.all.news.own.take();
        self.all.news.told = false;
        if self.all.on() {
            return;
        }
        let settings = &self.config.updates;
        let own_tag = self.updates.newer.as_ref().map(|new| new.tag.clone());
        let own = own_tag.as_deref().map(|tag| New {
            tag,
            announced: own_news.as_deref() != Some(tag),
            hidden: view::update_hidden(tag, &settings.hidden_version),
        });
        let other = self.other_update.clone();
        let fleet_tag = other.as_ref().and_then(|other| other.newer.as_ref());
        let fleet = fleet_tag.map(|new| New {
            tag: &new.tag,
            announced: settings.announced_other == new.tag,
            hidden: view::update_hidden(&new.tag, &settings.hidden_other),
        });
        let speaks = other
            .as_ref()
            .is_some_and(|other| words::fleet_speaks(&other.installed));
        let can_update = self.updates.blocked.is_none();
        let Some(news) = words::news(own, can_update, fleet, speaks) else {
            return;
        };
        let click = match news.click {
            Click::Read => BalloonClick::About,
            Click::WinCraft => BalloonClick::Update,
            Click::Fleet => BalloonClick::UpdateFleet,
            Click::Both => BalloonClick::UpdateAll,
        };
        self.update_notice(&news.text, click);
        if let Some(new) = fleet_tag.filter(|_| news.names_fleet) {
            self.config.updates.announced_other = new.tag.clone();
            self.save_config();
        }
    }
}
