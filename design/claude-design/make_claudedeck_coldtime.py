"""Draw the cold time setting (0.20.146) in ClaudeDeck.dc.html: section 10's settings and the end of section 18.

Usage: python -I make_claudedeck_coldtime.py <in.html> <out.html>
Input is the v69 page.
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "Cold after (hours)" not in page, "already drawn"

old_row = ('<div class="srow"><span>Fold chats idle for over 1 day</span><span class="sw on"><span></span></span></div>')
assert page.count(old_row) == 1
NUM = ('<span style="display:inline-flex;align-items:center;justify-content:flex-end;width:64px;height:26px;padding:0 8px;'
       'box-sizing:border-box;border:1px solid var(--border);border-bottom:1px solid var(--text2);border-radius:4px;'
       'background:var(--raised);font-size:13px">{v}</span>')
new_rows = ('<div class="srow"><span>Fold idle chats</span><span class="sw on"><span></span></span></div>'
            '<div class="srow" style="align-items:flex-start"><span>Cold after (hours)<br><span style="font-size:12px;'
            'color:var(--text2)">A chat with no activity for this many hours goes to Cold chats.</span></span>'
            + NUM.format(v="48") + "</div>")
page = page.replace(old_row, new_rows, 1)

old_li = "<li>The setting <b>Fold chats idle for over 1 day</b> keeps its job: off, there is no cold area at all.</li>"
assert page.count(old_li) == 1
page = page.replace(old_li, "<li>The setting <b>Fold idle chats</b> keeps its job: off, there is no cold area at all. "
                    "How long a chat waits before it goes cold is the setting <b>Cold after (hours)</b>, below.</li>", 1)


def legend_mark(label):
    m = re.search(r'<div class="lg">(<svg class="mk"(?:(?!</svg>).)*</svg>)<span>' + re.escape(label) + "</span>", page)
    assert m, label
    return m.group(1)


COOL, COLD, FROZEN = legend_mark("Idle, cooling"), legend_mark("Idle, cold"), legend_mark("Idle, frozen")


def mi(t, check=False, k=""):
    c = '<span style="width:16px;flex:none;color:var(--text)">✓</span>' if check else '<span style="width:16px;flex:none"></span>'
    return f'<div class="mi"><span style="display:flex">{c}{t}</span><span class="mk2">{k}</span></div>'


def qmenu(theme, fold):
    return (f'<div class="{theme} menu" style="width:290px">' + mi("Fade when the mouse is away", True)
            + mi("Only open windows") + mi("Stay on top", True) + mi("Mini mode")
            + mi(fold, True) + mi("Show a count on the tray icon", True)
            + '<div class="msep"></div>' + mi("View ›") + '<div class="msep"></div>' + mi("All settings…") + "</div>")


def stage(mk, name, when):
    return (f'<div style="display:flex;align-items:center;gap:8px;padding:6px 0;border-bottom:1px solid var(--raised)">{mk}'
            f'<span style="width:110px">{name}</span><span style="color:var(--text2);font-size:13px">{when}</span></div>')


def timeline(theme):
    return (f'<div class="{theme} settings" style="width:480px">'
            + stage(COOL, "Idle, cooling", "from the last activity until 48 h")
            + stage(COLD, "Idle, cold", "from 48 h (the cold time): blue, in Cold chats")
            + stage(FROZEN, "Idle, frozen", "from 4 days (2 days after the cold time)")
            + "</div>")


def cap(t):
    return f'<div class="cap">{t}</div>'


block = (
    '<h3 style="margin-top:28px">The cold time is a setting (built in 0.20.146)</h3>'
    "<p>A chat goes cold after a time you set, 48 hours by default (it was a fixed day). Settings → Plugins → "
    "ClaudeDeck: the toggle is now <b>Fold idle chats</b>, and right under it is the number row <b>Cold after "
    "(hours)</b>, from 1 to 720, with the help “A chat with no activity for this many hours goes to Cold chats.” "
    "The quick settings menu row names the time: “Fold chats idle for over 2 days” by default. It says whole days "
    "when the hours make whole days, and hours otherwise, for example “Fold chats idle for over 36 h”.</p>"
    "<p>The idle mark follows the same time: <b>cooling</b> until the cold time, <b>cold</b> (blue) from the cold "
    "time, and the snowflake (<b>frozen</b>) 2 days after that. The cold header keeps whole days in its age range, "
    "so with 48 hours the smallest is “2 days”.</p>"
    '<div class="side">'
    f'<div>{cap("Quick settings, 48 h (the default)")}{qmenu("dark", "Fold chats idle for over 2 days")}</div>'
    f'<div>{cap("Quick settings, 36 h")}{qmenu("light", "Fold chats idle for over 36 h")}</div>'
    f'<div>{cap("The idle mark with 48 h")}{timeline("dark")}</div>'
    "</div>"
)

anchor = "</section><section><h2>19. Search in ClaudeDeck"
assert page.count(anchor) == 1
page = page.replace(anchor, block + anchor, 1)
open(dst, "w", encoding="utf-8", newline="").write(page)
print("written", dst, len(page.encode("utf-8")), "bytes")
