"""Add section 24, the "Waits for you" tab (built in 0.20.158), to ClaudeDeck.dc.html.

Usage: python -I make_claudedeck_waits.py <in.html> <out.html>
Input is the v87 page. The section goes in before the "Rules" section.
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "24. The Waits for you tab" not in page, "section 24 is already in the page"


def mark(needle):
    m = re.search(r'<svg class="mk"(?:(?!</svg>).)*' + re.escape(needle) + r'(?:(?!</svg>).)*</svg>', page)
    assert m, needle
    return m.group(0)


MK = {
    "approve": mark("M7 1.2 13 12.3H1z"),
    "asks": mark("M7 1.5a5.3"),
    "done": mark('fill="var(--ok)"/><path d="M4 7.2'),
}

s11 = page[page.index("<h2>11."):page.index("<h2>12.")]
m = re.search(r'<div class="ghead"[^>]*>(<svg.*?</svg>)(<svg.*?</svg>)<span class="gname">home2', s11, re.S)
assert m
SERVER = m.group(2)

CSS = """
.wtn{min-width:18px;height:16px;padding:0 5px;border-radius:8px;background:var(--warn);color:var(--win);font-size:12px;font-weight:700;line-height:16px;text-align:center}
.wsrv{display:inline-flex;align-items:center;gap:3px;flex:none;margin-left:6px;font-size:12px;color:var(--text2)}
.wsrv svg{width:12px;height:12px}
.wempty{padding:30px 20px;text-align:center}
.wempty b{display:block;font-size:13px;color:var(--text);font-weight:600;margin-bottom:6px}
.wempty span{font-size:12px;color:var(--text2);line-height:1.45}
"""
page = page.replace("</style>", CSS + "</style>", 1)

ROWS = [
    ("approve", "WinCraft Rust", "main", "6 min", "Waits for your OK to run a command", None),
    ("approve", "F1os Fable Session", "f1-code-review", "1 min", "Waits for your OK to edit a file", None),
    ("asks", "WinCraft design", "design", "12 min", "Which tab should ClaudeDeck open on?", None),
    ("asks", "Fork of Verdict law search", "search", "3 min", "Keep the old index or build a new one?", None),
    ("done", "NewsHQ parser", "main", "2 h", "The March import finished with no errors.", None),
    ("done", "AgentSKU design", "main", "40 min", "The product photos are ready.", None),
    ("asks", "swift-secure", "main", "8 min", "Keep the old token or make a new one?", "home2"),
]


def tabs(count):
    badge = f'<span class="wtn">{count}</span>' if count else ""
    return ('<div class="tabs"><span class="tab">Chats</span>'
            f'<span class="tab on" style="white-space:nowrap">Waits for you{badge}</span>'
            '<span class="tab">News<span class="tabn">4</span></span>'
            '<span class="tab">Servers</span><span class="tab">Stats</span></div>')


def row(k, n, b, t, line, srv):
    where = f'<span class="wsrv">{SERVER}{srv}</span>' if srv else ""
    return (f'<div class="row two"><span style="width:10px;flex:none"></span>{MK[k]}'
            f'<div class="body" style="min-width:0;flex:1"><div class="l1"><span class="nm">{n}</span>{where}'
            f'<span class="tag">{b}</span><span class="tm">{t}</span></div><div class="t2">{line}</div></div></div>')


def deck(theme, rows, width=400):
    if rows:
        body = "".join(row(*r) for r in rows)
    else:
        body = ('<div class="wempty"><b>Nothing waits for you.</b><span>Chats that ask you, need your OK or have '
                'a reply you have not opened show here.</span></div>')
    return f'<div class="{theme} deck" style="width:{width}px">{tabs(len(rows))}<div class="list">{body}</div></div>'


SECTION = (
    '<section><h2>24. The Waits for you tab (built in 0.20.158)</h2>'
    "<p>Decided by the user on 2026-12-14: a tab with only the chats that wait for you, so nothing needs "
    "unfolding to find them. It was built first (0.20.158, commit 4631f7c) and drawn here after.</p>"
    '<div class="side">'
    f'<div><div class="cap">Dark: 6 PC chats, then 1 server chat</div>{deck("dark", ROWS)}</div>'
    f'<div><div class="cap">Light</div>{deck("light", ROWS[:5])}</div>'
    f'<div><div class="cap">Empty: no count on the tab</div>{deck("dark", [])}</div>'
    "</div>"
    '<h3 style="margin-top:24px">How it behaves</h3><ul>'
    "<li>The tabs: <b>Chats</b>, <b>Waits for you</b>, <b>News</b>, <b>Servers</b> (only while servers are listed), "
    "<b>Stats</b>. The window still opens on <b>Chats</b>; <code>Ctrl+Tab</code> goes round the tabs.</li>"
    "<li>The count on the tab is how many chats it lists, in the amber of the <b>Asks</b> mark. At 0 there is no count.</li>"
    "<li>It lists every PC chat that needs approval, asks you, or has a reply you have not opened (<b>Done</b>), "
    "wherever it sits on <b>Chats</b>: in a folded group, under <b>Cold chats</b>, or as a fork under a folded chat. "
    "Hidden chats are left out.</li>"
    "<li>Order: needs approval, then asks you, then done; in each, the longest wait first. Then the server chats "
    "that need approval or ask you, in the same order, with the server icon and name, without the server lines.</li>"
    "<li>One flat list: no group headers, no fold arrows, no tree lines and no drag (<code>Alt+↑</code> and "
    "<code>Alt+↓</code> move nothing here).</li>"
    "<li>Each row is the row of <b>Chats</b>: mark, line of text, time, project and branch, token mark, Quick access "
    "number and note, with the same click, right-click menu and keys (<code>↑</code> <code>↓</code> "
    "<code>Home</code> <code>End</code> <code>Enter</code> <code>1</code>–<code>9</code> <code>N</code> "
    "<code>K</code> <code>Ctrl+C</code>). A click on a server chat opens a terminal there.</li>"
    "<li>Opening a <b>Done</b> chat marks its reply as seen, so it leaves the list.</li>"
    "</ul></section>"
)

at = page.index("<section><h2>Rules</h2>")
page = page[:at] + SECTION + page[at:]
open(dst, "w", encoding="utf-8", newline="").write(page)
print("ok", len(page))
