use std::cell::RefCell;

use super::*;
use crate::core::app::tests::as_app;
use crate::core::sha256;
use crate::FLEET;

const LIST: &str = "https://api.github.com/repos/OliverD25/fleet/releases?per_page=10";
const FILES: &str = "https://github.com/OliverD25/fleet/releases/download/v0.7.1/";

/// GitHub with one release whose fleet.exe holds `exe`.
struct Fake {
    exe: &'static str,
    /// The checksum file, or None: GitHub does not answer.
    sums: Option<String>,
    asked: RefCell<Vec<String>>,
}

impl Fetch for Fake {
    fn text(&self, url: &str) -> Result<String, String> {
        self.asked.borrow_mut().push(url.to_string());
        let sums = self.sums.clone().ok_or("no network")?;
        if url != LIST {
            return Ok(sums);
        }
        let asset = |name: &str| serde_json::json!({ "name": name, "browser_download_url": format!("{FILES}{name}") });
        let release = |tag: &str| {
            serde_json::json!({ "tag_name": tag, "html_url": "", "body": "", "prerelease": true,
                "assets": [asset("fleet.exe"), asset(update::SUMS_ASSET)] })
        };
        Ok(serde_json::json!([release("v0.7.0"), release("v0.7.1")]).to_string())
    }

    fn to_file(
        &self,
        url: &str,
        dest: &Path,
        _progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
    ) -> Result<(), String> {
        self.asked.borrow_mut().push(url.to_string());
        std::fs::write(dest, self.exe).map_err(|err| err.to_string())
    }
}

/// How an install went, the files its installer was started from, and what
/// the network was asked for.
type Ran = (Result<(), String>, Vec<PathBuf>, Vec<String>);

fn run(name: &str, sums: Option<String>, code: Result<i32, String>) -> Ran {
    let dir = std::env::temp_dir().join(format!("wincraft-other-{name}-{}", std::process::id()));
    let web = Fake {
        exe: "the new fleet",
        sums,
        asked: RefCell::default(),
    };
    let mut started = Vec::new();
    let result = install_from(&FLEET, &web, &dir, &mut |exe| {
        assert_eq!(std::fs::read_to_string(exe).unwrap(), "the new fleet");
        started.push(exe.to_path_buf());
        code.clone()
    });
    assert!(!dir.exists(), "nothing is left behind");
    (result, started, web.asked.into_inner())
}

fn good_sums() -> String {
    let file = std::env::temp_dir().join(format!("wincraft-other-sum-{}", std::process::id()));
    std::fs::write(&file, "the new fleet").unwrap();
    let sum = sha256::of_file(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    format!("{sum}  fleet.exe\n")
}

#[test]
fn a_checked_download_is_installed_by_its_own_installer() {
    let (result, started, asked) = run("good", Some(good_sums()), Ok(install::DONE));
    assert_eq!(result, Ok(()));
    assert_eq!(started.len(), 1);
    assert!(started[0].ends_with("fleet.exe"));
    let files = [update::SUMS_ASSET, "fleet.exe"].map(|name| format!("{FILES}{name}"));
    assert_eq!(
        asked,
        [LIST.to_string(), files[0].clone(), files[1].clone()]
    );
}

#[test]
fn a_download_that_is_wrong_or_missing_starts_nothing() {
    let wrong = format!("{}  fleet.exe\n", "0".repeat(64));
    for (name, sums) in [("wrong", Some(wrong)), ("offline", None)] {
        let (result, started, _) = run(name, sums, Ok(install::DONE));
        assert!(started.is_empty(), "{name}");
        let text = result.unwrap_err();
        assert!(text.starts_with("Fleet could not be downloaded."), "{text}");
        assert!(text.ends_with("get it from fleet.intellekt.dev."), "{text}");
    }
}

#[test]
fn an_installer_that_fails_or_is_stopped_is_said() {
    let (result, ..) = run("failed", Some(good_sums()), Ok(install::REFUSED));
    assert_eq!(
        result.unwrap_err(),
        "Fleet could not be installed. Get it from fleet.intellekt.dev."
    );
    let blocked = Err("os error 225".to_string());
    let (result, ..) = run("stopped", Some(good_sums()), blocked);
    let text = result.unwrap_err();
    assert!(
        text.starts_with("Windows did not start Fleet's installer."),
        "{text}"
    );
}

#[test]
fn wincraft_offers_what_fits_and_fleet_offers_nothing() {
    assert_eq!(offer(), Some(Offer::Install));
    INSTALLED.set(true);
    assert_eq!(offer(), Some(Offer::Open));
    as_app(&FLEET, || assert_eq!(offer(), None));
    INSTALLED.set(false);
}

/// Downloads the real newest Fleet and checks it, and installs nothing.
#[test]
#[ignore = "asks GitHub"]
fn the_real_fleet_downloads_and_passes_its_checksum() {
    let dir = std::env::temp_dir().join(format!("wincraft-other-real-{}", std::process::id()));
    let mut seen = 0;
    let result = install_from(&FLEET, &update::Web, &dir, &mut |exe| {
        seen = std::fs::metadata(exe).unwrap().len();
        println!("{seen} bytes, sha256 {}", sha256::of_file(exe).unwrap());
        Ok(install::DONE)
    });
    assert_eq!(result, Ok(()));
    assert!(seen > 5_000_000, "{seen} bytes");
    assert!(!dir.exists(), "nothing is left behind");
}
