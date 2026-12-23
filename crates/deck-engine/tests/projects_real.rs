//! A look at a real folder of the desktop app, run by hand. It prints counts,
//! states, ages and lengths, never a name or a text.
//!
//! `APP_FOLDER=<the app's folder of data> cargo test --release -p deck-engine
//! --test projects_real -- --ignored --nocapture`

use std::path::PathBuf;
use std::time::Instant;

use deck_engine::claude::app_projects::{moved_values, Reader};
use deck_engine::spaces::Spaces;

#[test]
#[ignore = "reads the folder named by APP_FOLDER"]
fn the_real_folder_reads() {
    let folder = std::env::var_os("APP_FOLDER").expect("APP_FOLDER");
    let moved = moved_values(PathBuf::from(&folder)).expect("the folder reads");
    println!(
        "moved values: {}, files found: {}, unpacked: {}",
        moved.values, moved.files, moved.unpacked
    );
    let mut reader = Reader::new(PathBuf::from(folder));
    let started = Instant::now();
    let spaces = reader.read();
    println!("first read: {:?}", started.elapsed());
    let again = Instant::now();
    assert_eq!(reader.read(), spaces);
    println!("second read: {:?}", again.elapsed());
    let now = deck_engine::time::now_ms();
    let age = |ms: u64| now.saturating_sub(ms) / 60_000;
    match spaces {
        Spaces::Unreadable(why) => println!("unreadable: {why}"),
        Spaces::Found(found) => {
            println!("projects: {}", found.len());
            for space in found {
                println!(
                    "project: {:?}, written {} min ago, name of {}, threads {}",
                    space.doing,
                    age(space.as_of),
                    space.name.chars().count(),
                    space.threads.len()
                );
                for thread in space.threads {
                    println!(
                        "  thread: {:?}, {:?} min ago, name of {}",
                        thread.doing,
                        thread.since.map(age),
                        thread.name.chars().count()
                    );
                }
            }
        }
    }
}
