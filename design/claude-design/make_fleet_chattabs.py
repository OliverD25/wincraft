"""Puts sections 37 and 38 into Fleet.dc.html: what was built on 2026-12-26 and 27.

The pictures were painted by the app's own tests with invented chats, or are
parts of the approved drawing design/fleet/chat-tabs/design.png. Run from the
repo root, after make_fleet_ideas.py and before make_fleet_nav.py:
python -I -X utf8 design/claude-design/make_fleet_chattabs.py
Safe to run twice."""
import base64
import re
from pathlib import Path

HERE = Path(__file__).parent
PAGE = HERE / "Fleet.dc.html"


def pic(name, width, alt):
    data = base64.b64encode((HERE / "pictures" / f"{name}.webp").read_bytes()).decode()
    return f'<img src="data:image/webp;base64,{data}" alt="{alt}" style="width:{width}px;max-width:100%;display:block;border-radius:8px">'


def cap(words, body):
    return f'<div><div class="cap">{words}</div>{body}</div>'


def side(*parts):
    return '<div class="side" style="margin-bottom:16px">' + "".join(parts) + "</div>"


def head(letter, words, first=False, part=37):
    return f'<h3 style="margin-top:{26 if first else 34}px">{part}{letter}. {words}</h3>'


def monitor(words, *boxes):
    """A monitor, 300 x 169; each box: left, bottom, width, height, words, accent."""
    out = ""
    for left, bottom, width, height, text, accent in boxes:
        look = "border:1px solid #e1ad66;background:#2d2b2b" if accent else "border:1px dashed #6b6868;background:none"
        out += (f'<span style="position:absolute;left:{left}px;bottom:{bottom}px;width:{width}px;height:{height}px;box-sizing:border-box;border-radius:4px;{look};'
                f'font-size:12px;line-height:{height - 2}px;text-align:center;color:#f3f2f2;white-space:nowrap">{text}</span>')
    bar = '<span style="position:absolute;left:0;right:0;bottom:0;height:12px;background:#2d2b2b"></span>'
    return cap(words, f'<div style="position:relative;width:300px;height:169px;background:#1c1a19;border:1px solid #6b6868;border-radius:6px;overflow:hidden">{bar}{out}</div>')


TABS = (
    head("a", "Open chats as tabs (Fleet 0.20.0)", True)
    + "<p>Each open chat has a tab over the right part, and the list stays at the left. The tab of a chat you only looked at has its name in italics; the next chat you pick takes its place. "
      "<b>T</b> in the list, or a double-click on the tab, keeps it. The kept tabs are back after a restart.</p>"
    + side(cap("Four tabs, the last one is only a look (approved drawing)", pic("tabs-row-dark", 1000, "Fleet with four tabs over the right part")))
    + side(cap("The same, light", pic("tabs-row-light", 1000, "The row of tabs in the light theme")))
    + side(cap("Ctrl+Tab, while you hold Ctrl", pic("tabs-list", 1000, "The list of open tabs, last used first")))
    + side(cap("How a tab looks", pic("tabs-looks", 692, "A tab picked, not picked, under the mouse, as a preview, and with a new reply")))
    + '<table class="ixt"><tr><th>Keys</th><th>What happens</th></tr>'
    + "".join(f"<tr><td style='white-space:nowrap'>{a}</td><td>{b}</td></tr>" for a, b in (
        ("Ctrl+Tab, Ctrl+Shift+Tab", "The tab used before, and the other way round. The tabs at the top keep Alt+1 to Alt+6, Alt+Page Down and Alt+Page Up."),
        ("Ctrl+W", "Closes the tab. With no tab left it hides Fleet."),
        ("Ctrl+Shift+T", "Opens the tab closed last again."),
        ("T in the list", "Keeps the picked chat in a tab of its own."),
        ("Right-click a tab", "Close, Close the others, Close those at the right, Close all, Keep open, Open the chat, Open the closed tab again."),
    )) + "</table>")

TOP = (
    head("b", "A blue line round a window that stays on top (Fleet 0.20.0, WinCraft 0.38.0)")
    + "<p>The line is 2 px, #6cb2f2 in the dark themes and #1f78c8 in the light ones. In Fleet it shows while the pin is on. "
      "WinCraft puts the same line round any window that \"Window: Toggle Always on Top\" keeps on top. It never takes a click.</p>"
    + side(cap("The pin is off", pic("on-top-off", 448, "Fleet without the blue line")), cap("The pin is on", pic("on-top-on", 448, "Fleet with the blue line")))
    + "<p>While Fleet has the keyboard, a thin line in the accent colour stands inside the blue one. A maximized window has square corners, and a full-screen film has no line.</p>")

CARDS = (
    head("c", "Win+Alt+Z goes to the question (Fleet 0.20.0)")
    + "<p>One key for every case. On the card with answers it gives you the keyboard. On the small card it opens the chat. With no card it opens the tab \"Waits for you\". The cards name the key.</p>"
    + side(cap("Before the key", pic("card-hint", 600, "The answer card with the line Win+Alt+Z: answer with the keyboard")),
           cap("After Win+Alt+Z: numbers, and the keys in one line", pic("card-keys", 600, "The answer card with the keyboard")))
    + side(cap("The small card", pic("card-small", 343, "The small card with Win+Alt+Z left of the button Open"))))

ORDER = (
    head("d", "The order of the tasks (Fleet 0.20.0)")
    + "<p>Three orders: as in the file, oldest first, newest first. The button on the page Tasks, or <b>S</b>, turns to the next one. Ready tasks stay above the waiting ones.</p>"
    + side(cap("The page Tasks: the button at the right", pic("order-page", 700, "The page Tasks with the button Newest first")),
           cap("The tab Tasks: the menu of Sort", pic("order-menu", 460, "The menu of Sort with the part Tasks in a project"))))

FILES = (
    head("e", "A right-click on a file in a step (Fleet 0.21.0)")
    + "<p>A click opens the file as before. A right-click lets you choose another app, for example a film editor in place of the player. "
      "\"Add an app to this list…\" remembers your app for this kind of file, and it stands first from then on. Nothing changes in Windows.</p>"
    + side(cap("A film", pic("open-with-dark", 560, "The menu of a film with four apps")), cap("The same, light", pic("open-with-light", 560, "The menu in the light theme")))
    + side(cap("A folder, a program and a script have no \"Open with\"", pic("open-with-script", 560, "The short menu of a script")))
    + "<p>It works on a name in every step, on its box and on its button Open. With the keyboard: the Menu key or Shift+F10.</p>")

NOTICES = (
    head("f", "Notices stand at the bottom right (Fleet 0.20.1, WinCraft 0.39.0)")
    + "<p>A notice covered the text box you were typing in. Chat apps have their text box at the bottom centre, so the notices moved to the corner.</p>"
    + side(monitor("Before: over the text box", (80, 24, 140, 26, "text box", False), (60, 18, 130, 26, "notice", True)),
           monitor("Now: in the corner", (20, 24, 130, 26, "text box", False), (164, 18, 130, 26, "notice", True)),
           monitor("Two notices: one above the other", (164, 18, 130, 26, "first", True), (164, 48, 130, 26, "second", True)),
           monitor("The text cursor is in the corner", (164, 18, 130, 26, "text box", False), (164, 137, 130, 26, "notice", True)))
    + "<p>The notice is 12 px from the edges of the monitor in front. A notice about an agent's change waits until you rest for 2 seconds, and 10 seconds at most.</p>")

BACK = (
    head("g", "A large way back from a task (built 2026-12-26, for Fleet 0.21.1)")
    + "<p>\"‹ All tasks\" was a small link. It is a button now: 38 px high, 16 px strong letters, words and border in the accent colour, with its key Esc. It is not filled, so Done stays the only filled button.</p>"
    + side(cap("A task", pic("back-dark", 560, "A task with the large button All tasks at the top left")), cap("The same, light", pic("back-light", 560, "The button in the light theme")))
    + side(cap("300 px wide: the links go under the buttons", pic("back-narrow", 300, "Both buttons side by side in a narrow window")))
    + "<p>\"Next task ›\" with N has the same size in the plain look. The row stays at the top while a long task scrolls, with a thin line under it then. It grows with the text size of the page.</p>")

SECTION = ('<section data-part="built-1226"><h2>37. Tabs for chats, and six smaller things (built 2026-12-26)</h2>'
           "<p>All of it comes from your words of that day. The pictures are painted by the app with invented chats, or come from the drawing you approved.</p>"
           + TABS + TOP + CARDS + ORDER + FILES + NOTICES + BACK + "</section>")

KEYS = (
    head("a", "Ctrl+P jumps to any session", True, 38)
    + "<p>A box at the top middle over the window, 640 px wide, less in a narrow window, with at most 12 rows. Before you type it lists the sessions, last used first; the one before the one you see is marked, so Ctrl+P and Enter go back to it. "
      "It finds hidden, archived and server chats too; the small grey word at the right says what they are.</p>"
    + side(cap("Just opened", pic("jump-empty", 1000, "The box with twelve sessions over Fleet")))
    + side(cap("After typing \"photo\"", pic("jump-typed", 640, "Five sessions that match, the letters in the accent colour")), cap("The same, light", pic("jump-light", 640, "The box in the light theme")))
    + "<p>Enter shows the session in Fleet. Ctrl+Enter opens it in the Claude app. For a server chat Enter opens a terminal there. Matches whose letters are far apart stand last. The row \"Find a session (Ctrl+P)\" in the quick settings opens the box too.</p>"
    + head("b", "F1 lists all keys", part=38)
    + "<p>The keys for the place where you are come first, with \"you are here\". The keys for the tabs, the whole window and any app are open too. Every other page is one line that unfolds. On a tall monitor all of it fits without scrolling.</p>"
    + side(cap("From the list of chats", pic("keys-folded", 1000, "The list of keys with ten folded pages")))
    + side(cap("One page unfolded with Enter", pic("keys-unfolded", 640, "The keys of the page Tasks unfolded")), cap("From an open task, light", pic("keys-light", 640, "The list of keys in the light theme")))
    + "<p>Typing filters the keys, folded ones too. The row \"All keys (F1)\" in the quick settings opens the list as well.</p>"
    + head("c", "The other new keys", part=38)
    + '<table class="ixt"><tr><th>Keys</th><th>What happens</th></tr>'
    + "".join(f"<tr><td style='white-space:nowrap'>{a}</td><td>{b}</td></tr>" for a, b in (
        ("Ctrl+→, Ctrl+←", "To the right part, and back to the list. F6 still goes to the other part."),
        ("F8, Shift+F8", "The next session that waits for you, and the one before. With none waiting, \"No session waits for you\" shows at the top right for a moment, in the look of \"Copied\"."),
        ("F11", "Covers the whole monitor, and back. Square corners, no border and no blue line; the title row stays. The maximize button then says \"Leave full screen (F11)\"."),
    )) + "</table>")

SECTION += ('<section data-part="built-1227"><h2>38. New keys (built 2026-12-27, Fleet 0.22.0)</h2>'
            "<p>You asked for a better key than F6, for a quick jump as in VS Code, and for a good use of the F keys. The pictures are painted by the app with invented chats.</p>"
            + KEYS + "</section>")

if __name__ == "__main__":
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="built-122[67]">.*?</section>', "", page, flags=re.S)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    PAGE.write_text(page[:rules] + SECTION + page[rules:], encoding="utf8", newline="\n")
