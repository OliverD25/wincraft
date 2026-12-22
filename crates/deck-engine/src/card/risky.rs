//! Whether a shell command can delete or overwrite things, so the card
//! shows it in red and asks "Allow anyway?" once more. A plain word list:
//! it may warn about a harmless command, never the other way round for
//! the words it knows.

/// Commands that delete or wipe, as the first word or anywhere after a
/// `;`, `|`, `&&` and the like.
const WORDS: [&str; 9] = [
    "rm",
    "del",
    "erase",
    "rmdir",
    "rd",
    "remove-item",
    "format",
    "dd",
    "truncate",
];
/// SQL objects a `drop` removes.
const DROPPED: [&str; 6] = ["table", "database", "schema", "index", "view", "column"];

/// The command's words, lower case, without quotes; `;`, `|`, `&`,
/// brackets and back ticks split words too.
fn words(command: &str) -> Vec<String> {
    command
        .split(|c: char| c.is_whitespace() || ";|&()`{}".contains(c))
        .map(|word| word.trim_matches(|c| c == '"' || c == '\'').to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

/// A word that is one of the commands, also with `.exe` or a folder
/// before it (`C:\Windows\System32\format.com`), and `mkfs.ext4`.
fn deletes(word: &str) -> bool {
    let name = word.rsplit(['\\', '/']).next().unwrap_or(word);
    let name = name
        .strip_suffix(".exe")
        .or_else(|| name.strip_suffix(".com"))
        .unwrap_or(name);
    WORDS.contains(&name) || name == "mkfs" || name.starts_with("mkfs.")
}

pub fn risky(command: &str) -> bool {
    let words = words(command);
    if words.iter().any(|word| deletes(word)) {
        return true;
    }
    let has =
        |from: usize, wanted: &[&str]| words[from..].iter().any(|w| wanted.contains(&w.as_str()));
    for (at, word) in words.iter().enumerate() {
        let next = words.get(at + 1).map(String::as_str);
        match (word.as_str(), next) {
            ("git", Some("push")) if has(at + 2, &["--force", "-f", "--force-with-lease"]) => {
                return true
            }
            ("git", Some("push")) if words[at + 2..].iter().any(|w| w.starts_with("--force")) => {
                return true
            }
            ("git", Some("reset")) if has(at + 2, &["--hard"]) => return true,
            ("git", Some("clean")) => return true,
            ("drop", Some(object)) if DROPPED.contains(&object) => return true,
            _ => {}
        }
    }
    // An upper-case DROP is SQL even without a known object after it.
    command.split_whitespace().any(|word| word == "DROP")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deleting_and_overwriting_commands_are_risky() {
        for command in [
            "rm -rf target",
            "cd x && rm file.txt",
            "del /q *.log",
            "erase old.txt",
            "rmdir /s build",
            "rd /s /q build",
            "Remove-Item -Recurse C:\\temp\\x",
            "powershell -Command \"Remove-Item x\"",
            "git push --force origin main",
            "git push -f",
            "git push --force-with-lease",
            "git reset --hard HEAD~1",
            "git clean -fdx",
            "psql -c \"DROP TABLE users\"",
            "sqlite3 db.sqlite 'drop table users'",
            "TRUNCATE TABLE logs",
            "format D: /q",
            "mkfs.ext4 /dev/sdb1",
            "dd if=/dev/zero of=/dev/sda",
            "C:\\Windows\\System32\\format.com E:",
            "ls; rm x",
            "echo x | (rm y)",
        ] {
            assert!(risky(command), "{command}");
        }
    }

    #[test]
    fn everyday_commands_are_not() {
        for command in [
            "git status",
            "git push origin main",
            "git reset HEAD file.rs",
            "cargo test --quiet",
            "ls -la",
            "git log --format=%H",
            "grep -rn drop src",
            "npm run format-check",
            "rustfmt --check src/main.rs",
            "Get-ChildItem",
            "",
        ] {
            assert!(!risky(command), "{command}");
        }
    }
}
