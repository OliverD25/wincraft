"""Section 8: a submenu with no room on the right opens under its row (0.20.153)."""
import sys

src, dst = sys.argv[1], sys.argv[2]
s = open(src, encoding="utf-8").read()
assert "subfold" not in s, "already added"

END = 'Grey</span><span class="mk2"></span></div></div></div>'
assert s.count(END) == 1
sec9 = s.index("<h2>9. The keyboard</h2>")
at = s.index(END) + len(END)
assert at < sec9

CSS = (
    ".subfold .mi.subrow{background:var(--hover,rgba(255,255,255,.06))}"
    ".subfold .mi.subin{padding-left:26px}"
    ".subnote{max-width:260px;font-size:12px;color:var(--text2);margin-top:6px;line-height:1.45}"
)


def mi(label, keys="", cls=""):
    c = "mi" + (" " + cls if cls else "")
    return f'<div class="{c}"><span>{label}</span><span class="mk2">{keys}</span></div>'


TOP = [
    ("Open the chat", "Enter"),
    ("Pin to the top", ""),
    ("Give a Quick access number", "⏵"),
    ("Hide this chat", ""),
    ("Copy the name", "Ctrl+C"),
    ("Rename the window…", "F2"),
]


def chat_menu(open_):
    rows = [mi(a, b) for a, b in TOP]
    rows.append('<div class="msep"></div>')
    rows.append(mi("Fold its forks"))
    rows.append(mi("Move to group", "⏷" if open_ else "⏵", "subrow" if open_ else ""))
    if open_:
        rows += [mi(g, "", "subin") for g in ("WinCraft", "NewsHQ", "verdict-ai")]
    rows.append(mi("New group with this chat"))
    return '<div class="dark menu subfold">' + "".join(rows) + "</div>"


cards = (
    '<div><div class="cap">Narrow window: no room on the right (0.20.153)</div>'
    + chat_menu(False)
    + '<div class="subnote">A submenu row shows ⏵ when its submenu would not fit to the right of the menu. '
    "With room on the right, it opens to the side as before (› above).</div></div>"
    '<div><div class="cap">→ A click on Move to group</div>'
    + chat_menu(True)
    + '<div class="subnote">Its items open under the row, indented, and the arrow turns to ⏷. '
    "A second click folds them. The same works for Give a Quick access number and for Colour in the group menu. "
    "Only a picked item closes the menu. Before, the submenu lay over the menu and hid its items.</div></div>"
)

s = s[:at] + cards + s[at:]
i = s.index("</style>")
s = s[:i] + CSS + s[i:]
open(dst, "w", encoding="utf-8", newline="").write(s)
print("ok", len(s))
