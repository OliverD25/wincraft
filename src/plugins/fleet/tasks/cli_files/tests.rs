use std::cell::RefCell;
use std::sync::Arc;
use std::time::SystemTime;

use super::super::parse;
use super::*;

const LIST: &str = "### 7. Watch\n\n- [ ] 1. Cut `clips/first.mp4` and read [the plan](plan.md), \
    then [the page](https://example.com).\n- [ ] 2. Run `tools/go.ps1` in `clips/`.\n\
    - [ ] 3. Look.\n";

fn project(name: &str) -> Project {
    let dir = std::env::temp_dir().join(format!("fleet-task-files-{name}-{}", std::process::id()));
    for file in [
        "docs/my-tasks.md",
        "docs/plan.md",
        "clips/first.mp4",
        "tools/go.ps1",
    ] {
        let file = dir.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, LIST).unwrap();
    }
    let tasks = parse::tasks(LIST);
    let file = dir.join("docs").join("my-tasks.md");
    Project {
        name: "films".into(),
        files: Arc::new(files::there(&files::named(&tasks), &file, &dir)),
        gone: Arc::new(files::gone(&files::surely(&tasks), &file, &dir)),
        path: dir,
        file,
        modified: SystemTime::now(),
        tasks: Arc::new(tasks),
        checked: None,
        chat: None,
        chat_at: 0,
    }
}

fn apps_of(kind: &Kind) -> Vec<App> {
    let app = |name: &str| App {
        id: format!(r"C:\apps\{name}.exe"),
        name: name.to_string(),
    };
    match kind {
        Kind::File(ending) if ending == "mp4" => vec![app("Film Cutter"), app("Viewer")],
        Kind::File(_) => vec![app("Notes")],
        Kind::Folder | Kind::Runs => Vec::new(),
    }
}

fn ask(step: &str, file: Option<&str>, with: Option<&str>) -> Ask {
    Ask {
        project: "films".into(),
        number: 7,
        step: step.into(),
        file: file.map(str::to_string),
        with: with.map(str::to_string),
        dry_run: false,
    }
}

/// The reply, and what would have started.
fn told(project: &Project, ask: &Ask) -> (Value, Vec<String>) {
    let started = RefCell::new(Vec::new());
    let start = |app: &App, file: &Named| {
        let path = file.path.file_name().unwrap().to_string_lossy();
        started.borrow_mut().push(format!("{} {path}", app.name));
        Ok(())
    };
    let reply = answer(ask, project, &project.tasks[0], &apps_of, &start);
    (reply, started.into_inner())
}

#[test]
fn the_files_of_a_step_come_with_their_apps_and_nothing_starts() {
    let project = project("list");
    let (reply, started) = told(&project, &ask("1", None, None));
    let files = reply["data"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 2, "a web page is no file: {reply}");
    assert_eq!(reply["data"]["missing"], json!([]));
    assert_eq!(files[0]["file"], "clips/first.mp4");
    assert_eq!(files[0]["apps"], json!(["Film Cutter", "Viewer"]));
    let path = files[0]["path"].as_str().unwrap();
    assert!(path.ends_with(r"clips\first.mp4"), "{path}");
    assert_eq!(files[1]["apps"], json!(["Notes"]));
    assert!(plain(&reply["data"]).contains("clips/first.mp4  (file)\n  Film Cutter\n"));
    std::fs::remove_file(project.path.join("clips").join("first.mp4")).unwrap();
    let gone = Project {
        gone: Arc::new(files::gone(
            &files::surely(&project.tasks),
            &project.file,
            &project.path,
        )),
        ..project.clone()
    };
    let (reply, _) = told(&gone, &ask("1", None, None));
    assert_eq!(reply["data"]["missing"], json!(["clips/first.mp4"]));
    let (reply, _) = told(&project, &ask("2", None, None));
    assert_eq!(reply["data"]["files"][0]["kind"], "runs");
    assert_eq!(reply["data"]["files"][0]["apps"], json!([]));
    assert_eq!(reply["data"]["files"][1]["kind"], "folder");
    let (reply, _) = told(&project, &ask("3", None, None));
    assert!(plain(&reply["data"]).contains("names no file"), "{reply}");
    assert!(started.is_empty());
    let _ = std::fs::remove_dir_all(&project.path);
}

#[test]
fn a_file_opens_with_an_app_of_the_list_and_with_nothing_else() {
    let project = project("open");
    let film = Some("clips/first.mp4");
    let (reply, started) = told(&project, &ask("1", film, Some("film cutter")));
    assert_eq!(started, ["Film Cutter first.mp4"]);
    assert_eq!(reply["changes"][0]["to"], "Film Cutter");
    assert_eq!(reply["verify"]["passed"], true);

    let mut dry = ask("1", film, Some("Viewer"));
    dry.dry_run = true;
    let (reply, started) = told(&project, &dry);
    assert_eq!((reply["dry_run"].clone(), started.len()), (json!(true), 0));
    assert_eq!(reply["changes"][0]["to"], "Viewer");

    for (step, file, with, says) in [
        ("1", None, "Viewer", "more than one file"),
        ("1", Some("other.mp4"), "Viewer", "names no file"),
        ("1", film, r"C:\apps\Viewer.exe", "not in the list"),
        ("1", film, "Notes", "not in the list"),
        ("2", Some("tools/go.ps1"), "Notes", "not in the list"),
        ("2", Some("clips/"), "Notes", "not in the list"),
        ("3", None, "Notes", "names no file"),
    ] {
        let (reply, started) = told(&project, &ask(step, file, Some(with)));
        let message = reply["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains(says), "{step} {file:?} {with}: {reply}");
        assert!(started.is_empty());
    }
    let _ = std::fs::remove_dir_all(&project.path);
}
