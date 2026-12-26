//! What Windows really answers on this PC. These only list apps and read
//! icons. Run by hand: `cargo test open_with::tests::real -- --ignored
//! --nocapture --test-threads=1`.

use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetGuiResources, GetProcessHandleCount, GR_GDIOBJECTS, GR_USEROBJECTS,
};

use super::super::apps::{all, find, names};
use super::super::MOST;

fn held() -> (u32, u32, u32) {
    let mut handles = 0;
    unsafe {
        let own = GetCurrentProcess();
        GetProcessHandleCount(own, &mut handles);
        let gdi = GetGuiResources(own, GR_GDIOBJECTS);
        (handles, gdi, GetGuiResources(own, GR_USEROBJECTS))
    }
}

#[test]
#[ignore]
fn windows_lists_apps_for_the_usual_files() {
    for ending in ["mp4", "txt", "png", "pdf", "md", "nothing-has-this", ""] {
        let at = std::time::Instant::now();
        let apps = find(ending, &[]);
        println!(".{ending} in {:?}", at.elapsed());
        let all: Vec<String> = all(ending).into_iter().map(|app| app.name).collect();
        println!("  Windows: {}", all.join("; "));
        for one in &apps {
            let side = one.icon.as_ref().map(|icon| icon.side);
            println!("  {} [{}] icon {side:?}", one.app.name, one.app.id);
        }
        assert!(apps.len() <= MOST);
        assert!(!["mp4", "txt", "png"].contains(&ending) || !apps.is_empty());
    }
}

#[test]
#[ignore]
fn asking_again_and_again_keeps_nothing() {
    let ask = |times: usize| {
        for _ in 0..times {
            find("mp4", &[]);
            names("txt", &[]);
        }
        held()
    };
    let before = ask(5);
    let after = ask(40);
    println!("{before:?}, then {after:?}");
    assert!(after.0 < before.0 + 20, "handles: {before:?}, {after:?}");
    assert!(after.1 < before.1 + 10, "pictures: {before:?}, {after:?}");
    assert!(after.2 < before.2 + 10, "icons: {before:?}, {after:?}");
}
