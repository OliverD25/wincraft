//! Stamps each exe with the build date, its icons and the facts Windows shows
//! on the Details tab of its properties.

use std::path::Path;
use std::process::Command;

use winresource::{VersionInfo, WindowsResource};

/// What an exe says about itself: the names of its value in src/apps.rs that
/// Windows reads from the file.
struct Exe {
    name: &'static str,
    /// The exe's file name without ".exe".
    id: &'static str,
    /// "<publisher>.<name>", the exe's name in its manifest.
    assembly: &'static str,
    description: &'static str,
    company: &'static str,
    copyright: &'static str,
    page: &'static str,
    /// The exe's own icon, resource 1.
    icon: &'static str,
    /// The tray icon, resource 2.
    tray_icon: &'static str,
}

const WINCRAFT: Exe = Exe {
    name: "WinCraft",
    id: "wincraft",
    assembly: "OliverD25.WinCraft",
    description: "WinCraft - Windows 11 tray utilities",
    company: "WinCraft open-source project",
    copyright: "Copyright (c) 2026 OliverD25. MIT License.",
    page: "https://github.com/OliverD25/wincraft",
    icon: "assets/wincraft.ico",
    tray_icon: "assets/wincraft-tray.ico",
};

const FLEET: Exe = Exe {
    name: "Fleet",
    id: "fleet",
    assembly: "OliverD25.Fleet",
    description: "Fleet - all your coding agents and who needs you",
    company: "Fleet open-source project",
    copyright: "Copyright (c) 2026 OliverD25. MIT License.",
    page: "https://fleet.intellekt.dev/",
    icon: "assets/fleet.ico",
    tray_icon: "assets/fleet-tray.ico",
};

const EXES: [&Exe; 2] = [&WINCRAFT, &FLEET];

/// Days since 1970-01-01 to a civil date, so the About page can say when the
/// exe was built without pulling in a date crate.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Fleet's version, from `[package.metadata.fleet]` in Cargo.toml. The
/// package's own version is WinCraft's; each app counts its releases alone.
fn fleet_version() -> String {
    let manifest = std::fs::read_to_string("Cargo.toml").unwrap();
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[package.metadata.fleet]")
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("Cargo.toml gives [package.metadata.fleet] a version")
        .to_string()
}

fn main() {
    if let Some(id) = std::env::args().nth(1) {
        let exe = EXES.iter().find(|exe| exe.id == id).unwrap();
        compile(exe);
        return;
    }
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0);
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    println!("cargo:rustc-env=WINCRAFT_BUILD_DATE={year:04}-{month:02}-{day:02}");
    println!("cargo:rustc-env=FLEET_VERSION={}", fleet_version());
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");
    // Where the unit tests find the resources they link; see src/lib.rs.
    println!(
        "cargo:rustc-link-search=native={}",
        Path::new(&std::env::var("OUT_DIR").unwrap())
            .join(WINCRAFT.id)
            .display()
    );
    for exe in EXES {
        link(exe);
        println!("cargo:rerun-if-changed={}", exe.icon);
        println!("cargo:rerun-if-changed={}", exe.tray_icon);
    }
}

/// Compiles the exe's resources and links them into that exe only.
/// `WindowsResource::compile` prints a link line that gives them to every
/// exe of the package, so it runs in a second copy of this script, whose
/// output cargo never sees.
fn link(exe: &Exe) {
    let folder = Path::new(&std::env::var("OUT_DIR").unwrap()).join(exe.id);
    std::fs::create_dir_all(&folder).unwrap();
    let done = Command::new(std::env::current_exe().unwrap())
        .arg(exe.id)
        .env("OUT_DIR", &folder)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "the resources of {} did not compile:\n{}{}",
        exe.id,
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
    println!(
        "cargo:rustc-link-arg-bin={}={}",
        exe.id,
        folder.join("resource.res").display()
    );
}

/// "1.2.3" as Windows keeps it: sixteen bits for each number.
fn version_number(version: &str) -> u64 {
    let mut numbers = version.split('.').map(|part| part.parse().unwrap_or(0));
    (0..4).fold(0, |all, _| (all << 16) | numbers.next().unwrap_or(0))
}

fn compile(exe: &Exe) {
    // An exe that names its maker and purpose looks less like malware to
    // antivirus heuristics; Defender's ML flagged the bare 0.20.27 build.
    let mut res = WindowsResource::new();
    if exe.id == FLEET.id {
        let version = fleet_version();
        res.set("FileVersion", &version);
        res.set("ProductVersion", &version);
        res.set_version_info(VersionInfo::FILEVERSION, version_number(&version));
        res.set_version_info(VersionInfo::PRODUCTVERSION, version_number(&version));
    }
    res.set_icon_with_id(exe.icon, "1");
    res.set_icon_with_id(exe.tray_icon, "2");
    res.set("ProductName", exe.name);
    res.set(
        "FileDescription",
        &format!("{} (open source)", exe.description),
    );
    res.set("CompanyName", exe.company);
    res.set("LegalCopyright", exe.copyright);
    res.set("OriginalFilename", &format!("{}.exe", exe.id));
    res.set("InternalName", exe.id);
    res.set("Comments", exe.page);
    res.set_manifest(
        &r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="{assembly}" version="1.0.0.0" processorArchitecture="*"/>
  <description>{description}</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
                        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
</assembly>"#
            .replace("{assembly}", exe.assembly)
            .replace("{description}", exe.description),
    );
    res.compile().unwrap();
}
