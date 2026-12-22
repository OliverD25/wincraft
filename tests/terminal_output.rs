//! The exes have no console of their own. A command that a person types in
//! PowerShell must still show its answer there: `fleet --install` showed
//! nothing (2026-12-22).

use std::os::windows::process::CommandExt;
use std::process::Command;

/// A console that nobody sees.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[test]
fn a_typed_command_answers_in_the_terminal() {
    let base = std::env::temp_dir().join(format!("wincraft-terminal-{}", std::process::id()));
    let (script, shown) = (base.with_extension("ps1"), base.with_extension("txt"));
    let typed = "
        & $env:TERMINAL_TEST_EXE --quit
        $ui = $Host.UI.RawUI
        $all = New-Object System.Management.Automation.Host.Rectangle 0, 0, ($ui.BufferSize.Width - 1), 20
        for ($i = 0; $i -lt 50; $i++) {
            Start-Sleep -Milliseconds 100
            $text = -join ($ui.GetBufferContents($all) | ForEach-Object { $_.Character })
            if ($text.Trim([char]0, ' ')) { break }
        }
        [IO.File]::WriteAllText($env:TERMINAL_TEST_FILE, $text.Trim([char]0, ' '))";
    std::fs::write(&script, typed).unwrap();
    // This process has pipes, which its children get. Only a PowerShell that
    // Windows itself starts writes to a console, as a person's does.
    let start = "Start-Process powershell.exe -Wait -WindowStyle Hidden -ArgumentList \
        ('-NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"' + $env:TERMINAL_TEST_SCRIPT + '\"')";
    let done = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", start])
        .env("TERMINAL_TEST_EXE", env!("CARGO_BIN_EXE_fleet"))
        .env("TERMINAL_TEST_FILE", &shown)
        .env("TERMINAL_TEST_SCRIPT", &script)
        // No Fleet of this name runs, so nothing is closed.
        .env("FLEET_INSTANCE", "terminal-test")
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .unwrap();
    let text = std::fs::read_to_string(&shown).unwrap_or_else(|err| format!("nothing: {err}"));
    let _ = std::fs::remove_file(&shown);
    let _ = std::fs::remove_file(&script);
    assert!(done.success());
    assert!(text.contains("Fleet"), "the terminal shows {text:?}");
}
