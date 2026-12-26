use std::fs;

use super::super::parse;
use super::*;

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A project `p` with a worktree that has only the task list, and `_io`
/// beside the project.
fn place(name: &str) -> (Place, PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("fleet-files-{name}-{}", std::process::id()));
    let repo = root.join("p");
    for file in [
        "p/docs/my-tasks.md",
        "p/docs/plan.md",
        "p/README.md",
        "p/clips/a b.mp4",
        "p/clips/a.mp4",
        "p/tools/run.py",
        "p/wt/docs/my-tasks.md",
        "_io/sheet.pdf",
    ] {
        let file = root.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "x").unwrap();
    }
    let list = repo.join("wt").join("docs").join("my-tasks.md");
    (Place(root), repo, list)
}

#[test]
fn a_code_is_found_from_the_projects_folder_also_for_a_worktree() {
    let (_place, repo, worktree) = place("code");
    let main = repo.join("docs").join("my-tasks.md");
    for list in [&main, &worktree] {
        let code = |words: &str| by_code(list, &repo, words);
        let found = |words: &str| code(words).expect(words);
        assert!(found("clips/a.mp4").0.ends_with("p/clips/a.mp4"));
        assert!(found("clips\\a b.mp4").0.is_file());
        assert_eq!(found("tools/run.py:12").1, 12);
        assert!(found("clips/").0.is_dir());
        assert!(found("plan.md").0.is_file());
        assert!(found("_io/sheet.pdf").0.is_file());
        for other in [
            "clips/b.mp4",
            "python tools/run.py",
            "/my-tasks",
            ".",
            "..",
            "../",
            "C:\\Windows\\notepad.exe",
            "C:Cargo.toml",
            "\\\\server\\share\\a.md",
            "sheet.pdf",
        ] {
            assert_eq!(code(other), None, "{other}");
        }
    }
}

#[test]
fn a_link_is_found_from_the_lists_folder_first() {
    let (_place, repo, worktree) = place("link");
    let main = repo.join("docs").join("my-tasks.md");
    for list in [&main, &worktree] {
        let found = |url: &str| by_link(list, &repo, url).expect(url);
        assert!(found("plan.md").0.is_file());
        assert_eq!(found("plan.md#L12").1, 12);
        assert_eq!(found("plan.md#the-end").1, 1);
        assert_eq!(found("../README.md:3").1, 3);
        assert!(found("../../_io/sheet.pdf").0.is_file());
        assert!(found("../clips/a%20b.mp4").0.is_file());
        assert!(found("clips/a.mp4").0.is_file(), "written from the project");
        for other in [
            "",
            "#t7",
            "nothing.md",
            "C:/Windows/notepad.exe",
            "claude://chat",
        ] {
            assert_eq!(by_link(list, &repo, other), None, "{other}");
        }
    }
}

#[test]
fn only_codes_like_a_path_are_looked_for_and_only_those_there_count() {
    let (_place, repo, list) = place("named");
    let text = "### 1. Look\n\n- [ ] 1. Play `clips/a.mp4`, press `Ctrl+V`, type `review` and \
                `/my-tasks`.\n  You see: `clips/*.mp4` and `README.md`.\n\n\
                **Done when:** `clips/none.mp4` is there.\n";
    let named = named(&parse::tasks(text));
    let all: Vec<&str> = named.iter().map(String::as_str).collect();
    assert_eq!(
        all,
        ["/my-tasks", "README.md", "clips/a.mp4", "clips/none.mp4"]
    );
    let there: Vec<String> = there(&named, &list, &repo).into_iter().collect();
    assert_eq!(there, ["README.md", "clips/a.mp4"]);
}
