use super::*;

/// A task as the format writes it, with all its parts.
const CARD: &str = r#"
- **State:** Ready to test. Checked 2026-12-22: still open,
  with one more line.
- **You do:** start it and press `Enter`.
- **Next:** Part B, step 5
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Check first:** the page https://example.com/keys.

**Steps**

- [x] Part A: the terminal (2026-12-22; you said it is done: `Enter` works)

**Part B. Codex** (Ready to test)

- [x] 1-4. Codex is connected (2026-12-22, 20:11; checked in the log)
Start: open the terminal and paste this line. Open Fleet with
`Win+Alt+X`.

```powershell
mkdir x
1. not a step
```

Try it:

- [ ] 5. Type `Say hello` and press **Enter**. You see: a new row
   in Fleet.
- [ ] 6. Type `Create the file with the word
    hi in it.` and press it.
   ```bash
   cd /mnt/e
     pnpm test
   ```
   You should see "Tests: N passed".
- [ ] 7. Expect: the icons are red.
- [ ] 8. Click [the page](docs/a_(b).md), then click again. Expect: big. Click
  it once more. Expect: small.

Clean up:

- [ ] 9. Delete it.

**Report:** "107 done", or the number of the step
that looked wrong.

**Done when:** steps 5 and 6
work.

<details><summary>Why and history</summary>

- **Why:** a real approval needs you.
- [ ] 1. not a step either

</details>

<a id="t8"></a>
"#;

fn text(words: &str) -> Piece {
    Piece::Text(words.to_string())
}

fn code(words: &str) -> Piece {
    Piece::Code(words.to_string())
}

/// The body in short lines, to see its whole shape at once.
fn shape(body: &Body) -> Vec<String> {
    body.blocks
        .iter()
        .map(|block| match block {
            Block::Heading(words) => format!("# {words}"),
            Block::Text(pieces) => format!("text {}", plain(pieces)),
            Block::Step(step) => format!("{:?} {}", step.ticked, step.label),
            Block::Choice(choice) => format!("choice {}", choice.name),
        })
        .collect()
}

#[test]
fn a_card_with_boxes_reads_in_its_order() {
    let body = read(CARD, 100);
    assert_eq!(
        shape(&body),
        [
            "Some(true) ",
            "# Part B. Codex (Ready to test)",
            // A line with no blank before it belongs to the step above.
            "Some(true) 1-4",
            "text mkdir x\n1. not a step",
            "# Try it",
            "Some(false) 5",
            "Some(false) 6",
            "Some(false) 7",
            "Some(false) 8",
            "# Clean up",
            "Some(false) 9",
        ]
    );
    assert_eq!(body.you_do.as_deref(), Some("start it and press Enter."));
    assert_eq!(body.done_when, [text("steps 5 and 6 work.")]);
    let why: Vec<String> = body.why.iter().map(|pieces| plain(pieces)).collect();
    assert_eq!(
        why,
        [
            "Check first: the page https://example.com/keys.",
            "Why: a real approval needs you.",
            "1. not a step either"
        ]
    );
}

#[test]
fn a_step_knows_its_line_its_words_and_what_shows() {
    let body = read(CARD, 100);
    let steps: Vec<&Step> = body.steps().collect();
    let lines: Vec<&str> = CARD.lines().collect();
    for step in &steps {
        assert_eq!(lines[step.line - 101], step.first_line);
    }
    assert_eq!(
        steps[2].words,
        [
            text("Type "),
            code("Say hello"),
            text(" and press "),
            Piece::Bold("Enter".into()),
            text(".")
        ]
    );
    assert_eq!(steps[2].see, [text("a new row in Fleet.")]);
    assert_eq!(
        steps[3].words[1],
        code("Create the file with the word hi in it.")
    );
    assert_eq!(
        steps[3].words[3],
        Piece::Fence("cd /mnt/e\n  pnpm test".into())
    );
    assert_eq!(steps[3].see, [text("\"Tests: N passed\".")]);
    assert_eq!(
        copies(steps[3]),
        [
            "Create the file with the word hi in it.",
            "cd /mnt/e\n  pnpm test"
        ]
    );
    assert_eq!(plain(&steps[4].words), "Expect: the icons are red.");
    assert!(steps[4].see.is_empty());
    assert_eq!(
        steps[5].words[1],
        Piece::Link {
            words: "the page".into(),
            url: "docs/a_(b).md".into()
        }
    );
    assert!(plain(&steps[5].words).ends_with("Expect: big. Click it once more."));
    assert_eq!(steps[5].see, [text("small.")]);
}

#[test]
fn a_ticked_step_shows_its_proof_apart() {
    let body = read(CARD, 1);
    let steps: Vec<&Step> = body.steps().collect();
    assert_eq!(plain(&steps[0].words), "Part A: the terminal");
    assert_eq!(
        steps[0].proof.as_deref(),
        Some("2026-12-22; you said it is done: Enter works")
    );
    let one = |raw: &str| read(raw, 1).steps().next().cloned().unwrap();
    let plain_brackets = one("- [x] 1. Open it (the big one)");
    assert_eq!(plain_brackets.proof, None);
    assert_eq!(plain(&plain_brackets.words), "Open it (the big one)");
    let open = one("- [ ] 1. Open it (after 2026-12-22)");
    assert_eq!(
        (open.proof, plain(&open.words)),
        (None, "Open it (after 2026-12-22)".into())
    );
}

#[test]
fn a_key_stays_when_the_step_is_renumbered_or_ticked() {
    let keys = |raw: &str| -> Vec<String> { read(raw, 1).steps().map(|s| s.key.clone()).collect() };
    let was = keys("- [ ] 1. Open it\n- [ ] 2. Look\n- [ ] 3. Open it");
    assert_eq!(was, ["Open it", "Look", "Open it#2"]);
    let now = keys("- [x] 4. Open it (2026-12-22; seen)\n- [x] 7-8. Look\n- [ ] 9. Open it");
    assert_eq!(was, now);
    let long = "word ".repeat(40);
    let (a, b) = (keys(&format!("1. {long}a")), keys(&format!("1. {long}b")));
    assert!(a[0].len() < 80 && a != b, "{a:?}");
}

#[test]
fn the_old_layout_has_steps_with_no_box() {
    let raw = "- **State:** Ready\n- **Why:** you chose it.\n- **Also needed:** sizes.\n\n\
               1. not under Steps\n\n**Steps**\n\n\
               1. Get the link from each supplier:\n   - Pobedov (306\n     products);\n   - REVER.\n\
               2. Paste it. The size is\n   48. Then go.\n\nNote for you.\n\n\
               3. Open\nthe page <http://localhost:8104>.\n   ```bash\n   ls\n   ```\n\n\
               **Done when:** it runs.\n";
    let body = read(raw, 1);
    assert_eq!(
        shape(&body),
        [
            "text 1. not under Steps",
            "None 1",
            "None 2",
            "text Note for you.",
            "None 3"
        ]
    );
    let steps: Vec<&Step> = body.steps().collect();
    assert_eq!(
        plain(&steps[0].words),
        "Get the link from each supplier:\n\u{2022} Pobedov (306 products);\n\u{2022} REVER."
    );
    assert_eq!(plain(&steps[1].words), "Paste it. The size is 48. Then go.");
    assert_eq!(copies(steps[2]), ["ls"]);
    let why: Vec<String> = body.why.iter().map(|pieces| plain(pieces)).collect();
    assert_eq!(why, ["Why: you chose it.", "Also needed: sizes."]);
}

#[test]
fn a_decision_has_options() {
    let raw = "- **State:** Waits for your answer\n\n**What it is about**\n\nTwo libraries.\n\n\
               1. a number that is no step\n\n**Options**\n\n\
               - **Hide them, keep\n  the text**\n  (recommended): the same step.\n\
               - **B (Recommended):** write two times.\n- **Leave as it is**\n- Later: next year\n\n\
               **How to answer:** \"3: hide\".\n";
    let body = read(raw, 1);
    assert_eq!(
        shape(&body),
        [
            "# What it is about",
            "text Two libraries.",
            "text 1. a number that is no step",
            "choice Hide them, keep the text",
            "choice B",
            "choice Leave as it is",
            "choice Later",
        ]
    );
    let choices: Vec<&Choice> = body.choices().collect();
    assert_eq!(choices[0].words, [text("the same step.")]);
    let marks: Vec<bool> = choices.iter().map(|c| c.recommended).collect();
    assert_eq!(marks, [true, true, false, false]);
    assert_eq!(choices[1].words, [text("write two times.")]);
    assert_eq!(body.steps().count(), 0);
}

#[test]
fn a_task_with_no_steps_keeps_its_text() {
    let body = read(
        "- **State:** Ready\n\nJust call them.\n\n- first\n- **second**\n",
        1,
    );
    assert_eq!(
        shape(&body),
        [
            "text Just call them.",
            "text \u{2022} first",
            "text \u{2022} second"
        ]
    );
}

#[test]
fn a_part_with_words_after_it_is_a_heading_and_the_next_line_is_text() {
    let raw = "**Steps**\n\n**Part C: its own window.** State: Ready.\nDo not update first.\n\n\
               - [ ] 1. Go\n**Part D.**\n- [ ] 1. Go on\n\n**Bold** starts a sentence.\n";
    assert_eq!(
        shape(&read(raw, 1)),
        [
            "# Part C: its own window. State: Ready.",
            "text Do not update first.",
            "Some(false) 1",
            "# Part D.",
            "Some(false) 1",
            "text Bold starts a sentence."
        ]
    );
}

#[test]
fn pieces_that_do_not_close_stay_as_written() {
    assert_eq!(inline::pieces("a ** b `c [d](e"), [text("a ** b `c [d](e")]);
    assert_eq!(
        inline::pieces("**Press `X`** (see https://a.b/c_(d).)"),
        [
            Piece::Bold("Press ".into()),
            code("X"),
            text(" (see "),
            Piece::Link {
                words: "https://a.b/c_(d)".into(),
                url: "https://a.b/c_(d)".into()
            },
            text(".)")
        ]
    );
}

#[test]
fn odd_text_never_panics() {
    for raw in [
        "",
        "\n",
        "- [",
        "- [x]",
        "- [x] 1.",
        "```",
        "```\n1. x",
        "<details>",
        "**",
        "****",
        "[]()",
        "`",
        "``",
        "1-",
        "1-2.",
        "- [ ] (2026-12-22)",
        "\u{2022} \u{1f980}",
        "**Options**\n\n- ",
        "**Options**\n- ****",
        "- [ ] 1. a\n\t```\n\tb\n  c",
        "https://",
        "<https://>",
        "|a|b|",
        "####",
        "**Done when:**",
    ] {
        let _ = read(raw, 1);
        let _ = lines::box_at(raw);
    }
    assert_eq!(read("- [x] 1.", 1).steps().next().unwrap().label, "1");
}

#[test]
fn keys_to_press_are_not_copied() {
    let raw = "1. Press `Win+Alt+X`, `Enter`, `Ctrl+,`, `F5` or `\u{2193}`, type `codex`, `a+b`, `x` and `fun`. Press `W`, `Page Down` and `Ctrl+K Ctrl+S`.";
    let body = read(raw, 1);
    assert_eq!(
        copies(body.steps().next().unwrap()),
        ["codex", "a+b", "x", "fun"]
    );
}
