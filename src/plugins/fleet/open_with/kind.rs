//! Which files may be opened with another app.

use std::path::Path;

/// What a step's file is to the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder,
    /// Windows, or a program for it, would run the file and not show it. An
    /// app from Windows' list could do that too, so none is offered.
    Runs,
    /// Any other file, with its ending in small letters ("mp4"); empty when
    /// it has none.
    File(String),
}

/// What Windows itself takes for dangerous to open (`AssocIsDangerous`),
/// links that lead to any program, and scripts of the languages a developer
/// has on the PC.
const RUNS: [&str; 78] = [
    "ade",
    "adp",
    "app",
    "appinstaller",
    "application",
    "appref-ms",
    "appx",
    "appxbundle",
    "asp",
    "bas",
    "bat",
    "cer",
    "chm",
    "cmd",
    "com",
    "cpl",
    "crt",
    "csh",
    "diagcab",
    "exe",
    "fxp",
    "gadget",
    "grp",
    "hlp",
    "hta",
    "inf",
    "ins",
    "isp",
    "its",
    "jar",
    "js",
    "jse",
    "ksh",
    "lnk",
    "mad",
    "maf",
    "mda",
    "mde",
    "mjs",
    "msc",
    "msh",
    "msi",
    "msix",
    "msixbundle",
    "msp",
    "mst",
    "msu",
    "ops",
    "pcd",
    "pif",
    "pl",
    "prf",
    "prg",
    "ps1",
    "psc1",
    "psd1",
    "psm1",
    "py",
    "pyw",
    "pyz",
    "rb",
    "reg",
    "scf",
    "scr",
    "sct",
    "settingcontent-ms",
    "sh",
    "shb",
    "shs",
    "theme",
    "url",
    "vbe",
    "vbs",
    "website",
    "ws",
    "wsc",
    "wsf",
    "wsh",
];

impl Kind {
    pub fn of(file: &Path) -> Self {
        if file.is_dir() {
            return Self::Folder;
        }
        // Windows leaves dots and spaces at the end of a name out: "a.exe."
        // is "a.exe".
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let name = name.trim_end_matches(['.', ' ']);
        let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
        let ending = ending.to_lowercase();
        if RUNS.contains(&ending.as_str()) {
            Self::Runs
        } else {
            Self::File(ending)
        }
    }

    /// The word of `wincraft tasks apps`.
    pub fn word(&self) -> &str {
        match self {
            Self::Folder => "folder",
            Self::Runs => "runs",
            Self::File(_) => "file",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_windows_would_run_is_told_apart() {
        for runs in [
            "a.exe", "A.BAT", "a.cmd", "a.ps1", "a.vbs", "a.js", "a.msi", "a.md.lnk", "a.scr",
            "a.reg", "a.exe.", "a.exe. .", "a.py", "a.url",
        ] {
            assert_eq!(Kind::of(Path::new(runs)), Kind::Runs, "{runs}");
        }
        for (file, ending) in [
            ("clips/a.b.MP4", "mp4"),
            ("notes.txt", "txt"),
            ("LICENSE", ""),
            ("exe", ""),
            ("a.exe.md", "md"),
        ] {
            let kind = Kind::File(ending.to_string());
            assert_eq!(Kind::of(Path::new(file)), kind, "{file}");
        }
        assert_eq!(Kind::of(&std::env::temp_dir()), Kind::Folder);
    }
}
