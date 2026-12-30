//! Whether a name in a task is surely meant as a file, so that a missing one
//! may say "(file not found)". In doubt it is not: a false "not found" is
//! worse than no sign.

const ENDINGS: &[&str] = &[
    // Pictures, films, sound.
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "ico", "heic", "tif", "tiff", "psd", "mp4",
    "mov", "mkv", "avi", "webm", "wmv", "m4v", "mp3", "wav", "flac", "aac", "ogg", "m4a",
    // Documents and text.
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "rtf", "csv", "txt",
    "md", "log", // Code and programs.
    "rs", "py", "js", "ts", "tsx", "jsx", "json", "toml", "yaml", "yml", "xml", "html", "htm",
    "css", "scss", "sh", "ps1", "bat", "cmd", "sql", "c", "h", "cpp", "cs", "go", "java", "kt",
    "php", "rb", "swift", "lua", "ini", "cfg", "conf", "exe", "msi",
];

/// `separated`: a name with no folder is not enough, as for a name written
/// as code.
pub fn is_a_file(words: &str, separated: bool) -> bool {
    let path = words.split_once('#').map_or(words, |(path, _)| path);
    let path = match path.rsplit_once(':') {
        Some((path, line)) if !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()) => path,
        _ => path,
    };
    let odd = [
        '*', '?', '[', ']', '<', '>', '{', '}', '$', '%', '|', '"', '\n', ':',
    ];
    if path.contains(odd) || path.contains("...") || path.to_lowercase().contains("yyyy") {
        return false;
    }
    if path.starts_with(['~', '-']) {
        return false;
    }
    let has_folder = path.contains(['/', '\\']);
    let mut parts = path.split(['/', '\\']);
    let first = parts.next().unwrap_or_default();
    // "example.com/page.html" is an address with no scheme.
    if separated && !has_folder || has_folder && first.trim_start_matches('.').contains('.') {
        return false;
    }
    // A command with its arguments.
    if path.contains(char::is_whitespace) {
        let mut tokens = path.split_whitespace();
        let program = tokens.next().unwrap_or_default();
        let options = tokens.clone().any(|token| token.starts_with('-'));
        let files = path.split_whitespace().filter(|token| has_ending(token));
        if !program.contains(['/', '\\']) || options || files.count() > 1 {
            return false;
        }
    }
    has_ending(path)
}

fn has_ending(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
    name.rsplit_once('.').is_some_and(|(stem, ending)| {
        !stem.is_empty() && ENDINGS.iter().any(|one| ending.eq_ignore_ascii_case(one))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_and_a_known_ending_make_a_file() {
        for yes in [
            "clips/first.mp4",
            r"docs\plan.PDF",
            "src/main.rs:12",
            "docs/plan.md#L3",
            "../notes/a.txt",
            ".claude/notion-desk.json",
            "_io/sheet.xlsx",
            "clips/the first cut.mp4",
        ] {
            assert!(is_a_file(yes, true), "{yes}");
        }
    }

    #[test]
    fn in_doubt_it_is_no_file() {
        for no in [
            "first.mp4",
            "clips/",
            "tools/go",
            "origin/main",
            "feature/v1.2",
            "clips/*.mp4",
            "example.com/page.html",
            "https://a.example/b.md",
            "docs/<name>.md",
            "docs/{id}.json",
            "$HOME/a.txt",
            "%APPDATA%/x/log.txt",
            "~/notes/a.md",
            "docs/yyyy-mm.md",
            "host:/srv/a.log",
            "node tools/build.js",
            "tools/run.exe out/a.mp4",
            "tools/go.py --all a.txt",
            "my clips/first.mp4",
            "a/.../b.md",
        ] {
            assert!(!is_a_file(no, true), "{no}");
        }
        assert!(is_a_file("plan.md", false), "a link needs no folder");
        assert!(!is_a_file("example.com/a.html", false));
    }
}
