"""Add section 20, a notice when a chat needs you, to ClaudeDeck.dc.html.

Usage: python -I make_claudedeck_notice.py <in.html> <out.html>
Input is the v70 page. The section goes in before "Rules".
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "20. A notice when a chat needs you" not in page, "section 20 is already in the page"


def mark(needle):
    m = re.search(r'<svg class="mk"(?:(?!</svg>).)*' + re.escape(needle) + r'(?:(?!</svg>).)*</svg>', page)
    assert m, needle
    return m.group(0)


ASKS = mark("M7 1.5a5.3")
APPROVE = mark('M7 1.2 13 12.3H1z')

CSS = """
.ncard{width:360px;box-sizing:border-box;border:1px solid var(--border);border-radius:8px;background:var(--raised);
  color:var(--text);box-shadow:0 8px 28px rgba(0,0,0,.45);padding:10px 12px 12px;font-size:13px}
.ncard .na{display:flex;align-items:center;gap:6px;font-size:12px;color:var(--text2)}
.ncard .na .nx2{margin-left:auto;display:flex;color:var(--text2)}
.ncard .nm1{display:flex;align-items:flex-start;gap:8px;margin-top:8px}
.ncard .nm1 .mk{margin-top:2px}
.ncard .nt1{font-weight:600}
.ncard .nd{color:var(--text2);font-size:12px;margin-top:2px;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.ncard .nb{display:flex;gap:8px;margin-top:10px;justify-content:flex-end;align-items:center}
.ncard .nb .more{margin-right:auto;font-size:12px;color:var(--text2)}
.nbtn{height:26px;padding:0 14px;border-radius:4px;display:inline-flex;align-items:center;font-size:13px;
  background:var(--accent);color:#1c1a19;font-weight:600}
.ncard.hov{outline:1px solid var(--accent)}
"""
page = page.replace("</style>", CSS + "</style>", 1)

TILE = ('<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true"><rect x="0.5" y="0.5" width="13" height="13" '
        'rx="3" fill="var(--accent)"/><path d="M4 7h6M7 4v6" stroke="#1c1a19" stroke-width="1.6" stroke-linecap="round"/></svg>')
X = ('<span class="nx2" title="Close"><svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">'
     '<path d="M3 3l6 6M9 3l-6 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg></span>')


def card(theme, mk, title, detail, more="", hov=False):
    m = f'<span class="more">{more}</span>' if more else ""
    return (f'<div class="{theme} ncard{" hov" if hov else ""}"><div class="na">{TILE}<span>WinCraft · ClaudeDeck</span>{X}</div>'
            f'<div class="nm1">{mk}<div style="min-width:0"><div class="nt1">{title}</div><div class="nd">{detail}</div></div></div>'
            f'<div class="nb">{m}<span class="nbtn">Open</span></div></div>')


def cap(t):
    return f'<div class="cap">{t}</div>'


SW = '<span class="sw on"><span></span></span>'
settings = ('<div class="dark settings" style="width:520px"><div class="shead">Settings</div>'
            '<div class="srow"><span>Show a count on the tray icon</span>' + SW + '</div>'
            '<div class="srow" style="align-items:flex-start"><span>Notify when a chat needs you<br>'
            '<span style="font-size:12px;color:var(--text2)">A card above the taskbar when a chat asks you something '
            'or waits for your approval. A click opens the chat. Needs the Claude Code hook.</span></span>' + SW + '</div></div>')

section = (
    '<section><h2>20. A notice when a chat needs you (approved 2026-12-02)</h2>'
    "<p>Asked on 2026-12-02: the Claude app's own Windows notification opens the main Claude window when clicked, "
    "not the chat's own window. WinCraft cannot change where that click goes. So ClaudeDeck shows its own notice "
    "at the moment a chat needs you, and a click on it does what <b>Open the chat</b> (Enter on a row) does: the "
    "chat's own window comes to the front if it has one, otherwise the main Claude window shows that chat. After "
    "that you can turn off the Claude app's notifications, so you do not get two.</p>"
    "<p>Decided in the Q&amp;A of 2026-12-02: a notice for <b>Asks you</b> and <b>Needs approval</b> only; WinCraft's "
    "own notice card above the taskbar (the one QuickJump uses for Undo); quiet when the chat's window is in front, "
    "once per question, and while Windows Do not disturb is on; on by default. Approved by you on 2026-12-02 "
    "(“Approved, build it”).</p>"

    '<h3 style="margin-top:24px">The card</h3>'
    "<p>The same card as WinCraft's other notices, 360 px wide, 12 px from the right and bottom edges of the main "
    "monitor's work area (just above the taskbar). First line: the ClaudeDeck tile and “WinCraft · ClaudeDeck”, so you know who talks "
    "(Principle 1), and a ×. Then the chat's status mark, the line “{chat name} asks you” or “{chat name} needs "
    "your approval” in semibold, and under it the question or the command, cut after two lines. At the bottom "
    "right the amber <b>Open</b> button.</p>"
    '<div class="side">'
    f'<div>{cap("Asks you, dark")}{card("dark", ASKS, "WinCraft Rust asks you", "Where should the AI search rules live: in the global skills folder or in each project?")}</div>'
    f'<div>{cap("Needs approval, light")}{card("light", APPROVE, "F1os Fable Session needs your approval", "Bash: git push origin work/f1/review-health")}</div>'
    f'<div>{cap("A second chat while the first still waits, mouse on it")}{card("dark", ASKS, "Playwise - Kids Learn asks you", "Should the lesson screens keep the old colours?", more="1 more chat needs you", hov=True)}</div>'
    "</div>"

    + '<h3 style="margin-top:28px">How it behaves</h3><ul>'
    "<li><b>A click anywhere on the card, or Open:</b> opens the chat, the same as Enter on its row. For a terminal "
    "chat it brings the terminal to the front; for a server chat it does what Enter on a server chat does. The card "
    "closes.</li>"
    "<li><b>×:</b> closes the card. The chat keeps its mark in ClaudeDeck and the tray count.</li>"
    "<li><b>How long:</b> the card stays until you click it, close it, the chat no longer waits (you answered it "
    "somewhere else), or the chat's own window comes to the front. While the mouse rests on it, nothing changes "
    "under it.</li>"
    "<li><b>Several chats:</b> one card at a time, for the newest chat that needs you. While others still wait, "
    "the bottom left says “1 more chat needs you” (or “3 more chats need you”); a click on those words closes the "
    "card and opens ClaudeDeck with the chat that has waited longest picked.</li>"
    "<li><b>Quiet:</b> no card when the chat's own window is in front; one card per question, so the same question "
    "never shows twice. No card while a full-screen app, a game or a presentation runs, during Windows quiet time, "
    "or when Settings → System → Notifications is off (the mark and the tray count still show it). Windows 11 has "
    "no public way to read the Do not disturb switch itself, so it may not be seen (not checked yet). Every chat "
    "ClaudeDeck lists counts: Claude app chats, terminal chats and server chats.</li>"
    "<li><b>After a start:</b> no card for a question that began before WinCraft started or in its first 10 "
    "seconds, so a restart after an update does not show old questions again.</li>"
    "<li>No card while ClaudeDeck reads no chats (its window is closed and <b>Live in the tray</b> is off).</li>"
    "<li>The card never takes the keyboard, so typing in another app is not stopped.</li></ul>"

    + '<h3 style="margin-top:28px">The keyboard (Principle 4)</h3><ul>'
    "<li>A palette command <b>ClaudeDeck: Open the chat that needs you</b> opens the newest chat that asks you or "
    "waits for approval, and closes the card. With none, a balloon says “ClaudeDeck: no chat needs you now.”</li>"
    "<li>The same command is a hotkey in Settings → Hotkeys, with no keys until you set some.</li>"
    "<li>The command and the hotkey work also when the setting is off.</li></ul>"

    + '<h3 style="margin-top:28px">The setting</h3>'
    "<p>Settings → Plugins → ClaudeDeck: a new switch <b>Notify when a chat needs you</b>, right after "
    "<b>Show a count on the tray icon</b>, on by default. It needs the <b>Claude Code hook</b> row to say "
    "connected; without the hook ClaudeDeck does not know when a chat asks. The help line is fixed and always "
    "ends with “Needs the Claude Code hook.”</p>"
    f'<div class="side"><div>{cap("Settings → Plugins → ClaudeDeck")}{settings}</div></div>'

    + '<h3 style="margin-top:28px">Not done, on purpose</h3><ul>'
    "<li>Watching the main Claude window and moving the focus to the chat's own window when it opens: a jump you "
    "did not ask for breaks Principle 1, Never surprise the user.</li>"
    "<li>A Windows toast in the notification list: it needs WinCraft registered with Windows to get the click back; "
    "more work and more ways to break.</li></ul></section>"
)

anchor = "<section><h2>Rules</h2>"
assert page.count(anchor) == 1
page = page.replace(anchor, section + anchor, 1)
open(dst, "w", encoding="utf-8", newline="").write(page)
print("written", dst, len(page.encode("utf-8")), "bytes")
