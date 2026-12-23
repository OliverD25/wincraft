"""Writes section 29 (what came with Fleet 0.9.0, 0.10.0 and 0.11.0) into "Fleet.dc.html".

Run from the repo root, after make_fleet_twopart.py and make_fleet_tasks.py:
python -I -X utf8 design/claude-design/make_fleet_090.py
Safe to run twice: it replaces its own section."""
import re
import runpy
from pathlib import Path

HERE = Path(__file__).parent
PAGE = HERE / "Fleet.dc.html"
two = runpy.run_path(str(HERE / "make_fleet_twopart.py"), run_name="part")
row, group, header = two["row"], two["group"], two["header"]
ASK, WORK, DONE, IDLE, TABS = two["ASK"], two["WORK"], two["DONE"], two["IDLE"], two["TABS"]

CSS = """
.n9pill{position:absolute;left:50%;top:10px;transform:translateX(-50%);padding:4px 14px;border-radius:14px;border:1px solid var(--border);background:var(--panel);color:var(--text);font-size:18px;line-height:24px}
.n9num{width:16px;height:16px;box-sizing:border-box;border:1px solid var(--accent);border-radius:3px;color:var(--accent);font-size:12px;line-height:14px;text-align:center;flex:none;margin-top:1px}
.n9tip{display:inline-block;padding:5px 9px;border:1px solid var(--border);border-radius:4px;background:var(--panel);color:var(--text);font-size:12px;line-height:16px}
.n9set{padding:20px 24px 24px;font-size:14px;line-height:20px;box-sizing:border-box}
.n9set h4{font-size:20px;line-height:28px;margin:0 0 4px;font-weight:600}
.n9r{display:flex;align-items:center;gap:16px;min-height:52px;border-top:1px solid var(--border)}
.n9r>span:first-child{flex:1}
.n9r small{display:block;font-size:12px;line-height:16px;color:var(--text2)}
.n9k{padding:1px 7px;border:1px solid var(--border);border-radius:4px;font-size:12px;background:var(--raised)}
.n9m{background:color-mix(in srgb,var(--accent) 40%,transparent);color:var(--text)!important}
.n9st{display:flex;gap:12px;font-size:17px;line-height:25px;margin-top:14px}
.n9bx{width:18px;height:18px;box-sizing:border-box;border:1px solid var(--text2);border-radius:4px;flex:none;margin-top:4px}
.n9hd{font-size:13px;font-weight:600;color:var(--text2);margin:18px 0 6px}
"""


def numbered(html, number):
    """The chat's Quick access number, after its mark."""
    return html.replace('<div class="body">', f'<span class="n9num">{number}</span><div class="body">', 1)


def listing(first_number=False):
    first = row(ASK, "Fleet app", "main", "4 min", "Fleet 0.9.0 is ready. May I publish it?", True)
    second = row(WORK, "WinCraft design", "design", "2 min", "Editing the design page")
    if first_number:
        first, second = numbered(first, 1), numbered(second, 4)
    return ('<div class="list">' + group("WinCraft", 3) + first + second
            + row(DONE, "Release notes", "main", "26 min", "The notes are written.")
            + group("F1OS", 2, True) + row(WORK, "Catalog import", "feeds", "11 min", "Running the tests")
            + row(IDLE, "Order inbox", "main", "3 h", "The reply rules are in place.") + "</div>")


def part(size, body, width, pill=False):
    """One part of the window at a text size; the pill keeps its own size."""
    show = f'<span class="n9pill">{size}%</span>' if pill else ""
    return (f'<div style="width:{width}px;flex:none;position:relative;overflow:hidden">{show}'
            f'<div style="zoom:{size / 100}">{body}</div></div>')


def sized(list_size, page_size, pill):
    page = (f'<div class="p2h">{ASK}<span class="t">Fleet app</span></div>'
            '<div class="tabs" style="padding:0 14px"><span class="tab">Stats</span><span class="tab on">Tasks</span></div>'
            '<div style="padding:16px 20px"><div style="font-size:18px;font-weight:600">2. Test the forecast on the phone</div>'
            '<div style="font-size:15px;line-height:22px;margin-top:12px">5. Search for this town and tap the first result.</div>'
            '<div class="p2n" style="font-size:13px;line-height:19px">You see: the forecast of Kyiv, with seven days.</div></div>')
    return (f'<div class="dark deck w2" style="width:1100px;min-height:360px">{header(False, True, words=True)}<div class="parts">'
            + part(list_size, TABS + listing(), 460, pill == "list") + '<div class="split"></div>'
            + part(page_size, page, 636, pill == "page") + "</div></div>")


def switch(on):
    return f'<span class="sw{" on" if on else ""}" style="zoom:1.5"><span></span></span>'


def settings(theme):
    line = lambda name, more, end: f'<div class="n9r"><span>{name}{f"<small>{more}</small>" if more else ""}</span>{end}</div>'
    return (f'<div class="{theme} deck n9set" style="width:620px"><h4>WinCraft Chats</h4>'
            '<div style="color:var(--text2);margin-bottom:12px">The chat list is in the app Fleet now. Win+Alt+X opens it.</div>'
            '<span class="sbtn" style="height:32px;margin-bottom:16px">Open the Fleet app</span>'
            + line("Show the chat list in WinCraft", "", switch(False))
            + line("Connect to Claude Code", "", '<span class="sbtn">Connect</span>')
            + line("Connect to Codex", "", '<span class="sbtn">Connect</span>')
            + '<div class="n9hd">Hotkeys</div>'
            + line("Open the Fleet app", "", '<span style="display:flex;gap:4px"><span class="n9k">Win</span><span class="n9k">Alt</span><span class="n9k">X</span></span>')
            + '</div>')


def tip(names, on, words):
    tabs = "".join(f'<span class="tab{" on" if n == on else ""}">{n}</span>' for n in names)
    return (f'<div class="dark deck" style="width:360px;height:96px"><div class="tabs" style="padding:0 14px">{tabs}</div>'
            f'<div style="padding:8px 14px"><span class="n9tip">{words}</span></div></div>')


def marked(theme):
    """Two steps of a task with a mark from the first one's middle to the second one's hint."""
    m = lambda words, look="": f'<span class="n9m" style="{look}">{words}</span>'
    see = "font-size:15px;line-height:22px;color:var(--text2)"
    return (f'<div class="{theme} deck" style="width:560px;padding:16px 20px 20px;box-sizing:border-box">'
            '<div style="font-size:20px;line-height:28px;font-weight:600">2. Test the forecast on the phone</div>'
            f'<div class="n9st"><span class="n9bx"></span><div>4. Open the app and {m("wait for the map.")}<br>'
            f'<span style="{see}">{m("You see: the map of your town.")}</span></div></div>'
            f'<div class="n9st"><span class="n9bx"></span><div>{m("5. Search for this town: ")}{m("Kyiv", "font-family:Consolas,monospace")}<br>'
            f'<span style="{see}">{m("You see: the forecast")} with seven days.</span></div></div>'
            '<div class="menu" style="width:150px;margin:6px 0 0 190px"><div class="mi"><span>Copy</span><span class="mk2">Ctrl+C</span></div></div></div>')


def worded(mark, colour, word, name, time, text, picked=False):
    """A row with "Shapes and words": the status word starts the second line."""
    words = f'<span style="color:var(--{colour})">{word}</span> · {text}'
    return row(mark, name, "", time, words, picked)


def rows_110(theme):
    return (f'<div class="{theme} deck" style="width:400px"><div class="list">' + group("WinCraft", 3)
            + worded(ASK, "warn", "Asks you", "Fleet app and its download page", "4 min", "May I publish it?", True)
            + worded(WORK, "info", "Working", "WinCraft design and tasks", "2 min", "Editing the design page")
            + worded(IDLE, "text2", "Idle", "Release notes for the new version", "3 h", "The notes are written.") + "</div></div>")


def branch_states(theme):
    line, copied = two["branch_line"], two["OK"] + "Copied"
    one = lambda name, body: (f'<div style="display:flex;align-items:center;gap:16px"><span class="p2n" style="width:120px;margin:0">{name}</span>'
                              f'<div><div style="font-size:13px;font-weight:600;color:var(--warn)">Asks you · 4 min</div>{body}</div></div>')
    return (f'<div class="{theme} deck" style="width:460px;padding:14px 16px 10px;box-sizing:border-box">'
            + one("At rest", line("feat/quick-update"))
            + one("Under the mouse", line("feat/quick-update", style="background:var(--hover);color:var(--text)"))
            + one("After a click", line("feat/quick-update", copied)) + "</div>")


def cap(name, body):
    return f'<div><div class="cap">{name}</div>{body}</div>'


UPDATE = ('<div class="dark deck" style="width:560px;padding:10px"><div class="row selrow" style="min-height:48px;align-items:center;gap:12px;border-radius:4px;padding:4px 12px">'
          + two["FLEET_ICON"].replace('width="16" height="16"', 'width="24" height="24"')
          + '<span style="flex:1;font-size:14px;line-height:19px">Update Fleet to 0.9.0<br><span style="font-size:12px;color:var(--text2)">'
          'You have 0.8.0 · Fleet restarts after it</span></span><span class="sbtn">Update now</span></div></div>')

SECTION = (
    '<section data-part="v090"><h2>29. What came with Fleet 0.9.0 to 0.11.1 and WinCraft 0.35.0 (built 2026-12-23)</h2>'
    '<p>Drawn after the code, so this page and the apps say the same. The chats here are invented.</p>'
    '<h3 style="margin-top:26px">29a. Larger text, for each part alone <span class="rec">your picks</span></h3>'
    '<p>Ctrl and the mouse wheel change the part under the mouse. Ctrl+Plus and Ctrl+Minus change the part that has the keyboard, and Ctrl+0 brings its first size back. '
    'Rows, icons, buttons and menus grow with the text. The header and the width of the parts stay. '
    'The new size shows for a second. The list starts at 100%, the page at the right at 115%; both go up to 200%.</p>'
    + cap("The first sizes: list 100%, page 115%", sized(100, 115, ""))
    + '<div style="height:20px"></div>' + cap("The wheel over the list: 120%", sized(120, 115, "list"))
    + '<p style="margin-top:14px">In a list too narrow for its tabs, the names of the tabs grow less. In a row, the number of jobs goes first, then the context ring, then the time, so the chat\'s name stays readable.</p>'
    '<h3 style="margin-top:34px">29b. Fleet is the only chat list <span class="rec">your pick</span></h3>'
    '<p>WinCraft shows no list of its own. Its settings page for WinCraft Chats is short: where the list is, a button that opens it, and the switch that brings the old list back. The row for the settings file follows below. '
    'With the switch on, the page has all its settings again. The button says "Install the Fleet app" while Fleet is missing.</p>'
    '<div class="side">' + cap("Settings, Plugins, WinCraft Chats", settings("dark")) + cap("The same, light", settings("light")) + '</div>'
    '<h3 style="margin-top:34px">29c. Quick access numbers in Fleet</h3>'
    '<p>While WinCraft runs beside Fleet, a chat with a Quick access number shows it in a small box after its mark. '
    'Right-click a chat and pick "Give a Quick access number". Win+` and then the number opens the chat from any window. Without WinCraft nothing of it shows.</p>'
    '<div class="side">' + cap("Two chats with a number", f'<div class="dark deck" style="width:360px">{listing(True)}</div>')
    + cap("The same, light", f'<div class="light deck" style="width:360px">{listing(True)}</div>') + '</div>'
    '<h3 style="margin-top:34px">29d. Keys for Stats and Tasks <span class="rec">your picks</span></h3>'
    '<p>Ctrl+1 opens Stats and Ctrl+2 opens Tasks, from anywhere in the window. Tasks takes the keyboard at the step it kept. '
    'Ctrl+2 again goes back to Stats and the list. The tooltips name the keys.</p>'
    '<div class="side">' + cap("The mouse over Stats", tip(("Stats", "Tasks"), "Stats", "Stats (Ctrl+1)"))
    + cap("The mouse over Tasks", tip(("Stats", "Tasks"), "Tasks", "Tasks (Ctrl+2)")) + '</div>'
    '<h3 style="margin-top:34px">29e. A newer Fleet, in WinCraft\'s palette</h3>'
    '<p>When WinCraft itself has no update, the row at the top of the palette offers the one of Fleet.</p>' + UPDATE
    + '<h3 style="margin-top:34px">29f. Text you can mark and copy (Fleet 0.10.0) <span class="rec">your wish</span></h3>'
    '<p>Drag the mouse over the text of Tasks or Stats, also over several steps. Marked text has the accent at 40% behind it, and all its letters get the main text colour, grey words and code too. '
    'Marking ticks nothing: the boxes, buttons, icons and key hints stay unmarked. Ctrl+C copies, and so does the one entry of the right-click menu. '
    'The mouse is a text cursor over text and a hand over things to click. Marking with Shift and the arrows is not built.</p>'
    '<div class="side">' + cap("Two steps marked, with the right-click menu", marked("dark")) + cap("The same, light", marked("light")) + '</div>'
    '<h3 style="margin-top:34px">29g. More room for the names (Fleet 0.11.0) <span class="rec">your wish</span></h3>'
    '<p>The git branch is gone from the rows, in all sections from 27 on. The switch "Git branch" in the menu of the gear, under View, brings it back; it is off at first. '
    'The model stays in the row while its switch is on. With "Shapes and words" the status word has no column of its own: it starts the second line in its colour, and the names start further left.</p>'
    '<div class="side">' + cap("Shapes and words", rows_110("dark")) + cap("The same, light", rows_110("light")) + '</div>'
    '<p style="margin-top:18px">The branch stands on Stats, under the state, with the model. A click copies it: a green tick and "Copied" show for 1.5 seconds. The branch symbol before the name came with Fleet 0.11.1. '
    'In About, the branch has a row of its own after Project.</p>'
    '<div class="side">' + cap("The branch on Stats", branch_states("dark")) + cap("The same, light", branch_states("light")) + '</div></section>')

if __name__ == "__main__":
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="v090">.*?</section>', "", page, flags=re.S)
    page = re.sub(r"/\*v090\*/.*?/\*end v090\*/", "", page, flags=re.S)
    page = page.replace("</style>", "/*v090*/" + CSS + "/*end v090*/</style>", 1)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    PAGE.write_text(page[:rules] + SECTION + page[rules:], encoding="utf8", newline="\n")
