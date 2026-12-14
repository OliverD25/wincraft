"""Add section 23, all chats when no chat window is open, to ClaudeDeck.dc.html.

Usage: python -I make_claudedeck_nowindows.py <in.html> <out.html>
Input is the v83 page. The section goes in before the "Rules" section.
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "23. When no chat window is open" not in page, "section 23 is already in the page"


def mark(needle):
    m = re.search(r'<svg class="mk"(?:(?!</svg>).)*' + re.escape(needle) + r'(?:(?!</svg>).)*</svg>', page)
    assert m, needle
    return m.group(0)


MK = {
    "working": mark('stroke="var(--info)" stroke-opacity=".3"'),
    "done": mark('fill="var(--ok)"/><path d="M4 7.2'),
    "asks": mark("M7 1.5a5.3"),
    "idle": mark('r="4.6" fill="none" stroke="var(--text2)"'),
}

CSS = """
.nwline{display:flex;align-items:center;gap:7px;min-height:28px;padding:4px 10px;font-size:12px;color:var(--text);background:color-mix(in srgb,var(--info) 13%,transparent);border-bottom:1px solid var(--border)}
.nwline svg{flex:none}
.nwempty{padding:28px 18px;text-align:center;font-size:13px;color:var(--text2)}
.nwtip{background:var(--raised);border:1px solid var(--border);border-radius:6px;padding:6px 9px;font-size:12px;color:var(--text);box-shadow:0 6px 18px rgba(0,0,0,.45);width:190px}
"""
page = page.replace("</style>", CSS + "</style>", 1)

INFO = ('<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true"><circle cx="7" cy="7" r="6" fill="none" '
        'stroke="var(--info)" stroke-width="1.3"/><rect x="6.35" y="6" width="1.3" height="4.2" rx=".5" '
        'fill="var(--info)"/><circle cx="7" cy="4.2" r=".8" fill="var(--info)"/></svg>')
LINE = f'<div class="nwline">{INFO}<span>No chat windows are open. Showing all chats.</span></div>'


def chev():
    return ('<svg width="12" height="12" viewBox="0 0 10 10" style="flex:none" aria-hidden="true">'
            '<path d="M2 3.5l3 3 3-3" fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg>')


ROWS = [
    ("asks", "WinCraft design", "design", "1 min", "Which line should the empty list show?"),
    ("working", "F1os Fable Session", "f1-code-review", "3 min", "Running a command"),
    ("done", "VerdictAI - UA Legal AI platform", "main", "12 min", "Last: the import finished"),
    ("idle", "AgentSKU design", "main", "5 h", "Last: the product photos need no new work"),
]


def tabs():
    return ('<div class="tabs"><span class="tab on">Chats</span><span class="tab">News</span>'
            '<span class="tab">Servers</span><span class="tab">Stats</span></div>')


def deck(theme, fallback, width=380):
    if not fallback:
        body = '<div class="nwempty">No chat has a window open.</div>'
    else:
        rows = "".join(
            f'<div class="row two"><span style="width:10px;flex:none"></span>{MK[k]}'
            f'<div class="body" style="min-width:0;flex:1"><div class="l1"><span class="nm">{n}</span>'
            f'<span class="tag">{b}</span><span class="tm">{t}</span></div><div class="t2">{l}</div></div></div>'
            for k, n, b, t, l in ROWS)
        body = (LINE + f'<div class="gh2">{chev()}<span>Projects</span><span class="gc">{len(ROWS)}</span></div>'
                + rows)
    return f'<div class="{theme} deck" style="width:{width}px">{tabs()}<div class="list">{body}</div></div>'


def mini(theme):
    arrow = ('<div style="height:18px;display:flex;align-items:center;justify-content:center"><svg width="12" '
             'height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M4.5 2v8M7.5 4l2 2-2 2" fill="none" '
             'stroke="var(--text2)" stroke-width="1.2"/></svg></div>')
    marks = "".join(MK[k] for k, *_ in ROWS)
    col = (f'<div class="{theme} mini">{arrow}<span class="sepm"></span>'
           f'<span title="No chat windows are open. Showing all chats.">{INFO}</span>'
           f'<span class="sepm"></span>{marks}</div>')
    tip = f'<div class="{theme} nwtip">No chat windows are open. Showing all chats.</div>'
    return f'<div style="display:flex;align-items:flex-start;gap:8px">{col}<div style="margin-top:30px">{tip}</div></div>'


def cap(text):
    return f'<div class="cap">{text}</div>'


section = (
    '<section><h2>23. When no chat window is open (approved 2026-12-14)</h2>'
    "<p>Reported on 2026-12-14: with <b>Only open windows</b> on, the list is sometimes empty. That happens when "
    "every Claude chat window closes at once, for example when the Claude app restarts. Today the list then says "
    "only <b>No chat has a window open.</b></p>"
    "<p>Decided on 2026-12-14: when no chat window is open, ClaudeDeck shows all chats instead, under a slim blue "
    "line at the top: <b>No chat windows are open. Showing all chats.</b> The line has no button. As soon as a "
    "chat window opens, the list goes back to only open windows and the line goes away. The setting itself does "
    "not change.</p>"
    '<div class="side">'
    f'<div>{cap("Today: the empty list")}{deck("dark", False)}</div>'
    f'<div>{cap("New: all chats, dark")}{deck("dark", True)}</div>'
    f'<div>{cap("New: all chats, light")}{deck("light", True)}</div>'
    "</div>"

    '<h3 style="margin-top:24px">Mini mode</h3>'
    "<p>Mini mode does the same. Its column is narrow, so the note is a small blue info icon at the top, under the "
    "arrow to the full list. Rest the mouse on it for the tooltip <b>No chat windows are open. Showing all "
    "chats.</b></p>"
    '<div class="side">'
    f'<div>{cap("Dark, with the tooltip")}{mini("dark")}</div>'
    f'<div>{cap("Light")}{mini("light")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">How it behaves</h3><ul>'
    "<li>The fallback starts when <b>Only open windows</b> is on and ClaudeDeck finds no chat window open. It ends "
    "when one opens. The header does not change; the line is the only sign.</li>"
    "<li>A click on a chat opens it as with <b>Only open windows</b> off: in the main Claude window, with the app's "
    "own link.</li>"
    "<li>The Chats tab only. News, Servers and Stats do not change.</li>"
    "<li>With no chats at all, the list still says <b>No Claude chats yet.</b> as today.</li>"
    "<li>While the fallback is on, the header counts count all the chats shown.</li>"
    "<li>A hidden chat never counts as an open window, and hidden chats stay hidden. If every chat is hidden, there "
    "is no fallback: the list still says <b>No chat has a window open.</b></li>"
    "<li>With the search box open, the info line sits under the box, above the results. In mini mode the info "
    "icon sits above the news count badge, and the mini window grows 22 px for it.</li>"
    "</ul>"
    '<h3 style="margin-top:24px">Not possible: reopening windows</h3>'
    "<p>Two more wishes from 2026-12-14 cannot be built: a button that reopens the closed chat windows, and a click "
    "that opens a chat in a window of its own. The Claude app's chat link always opens the chat in the main window; "
    "its only \"new window\" link opens an empty window, not a given chat. Only the app's own buttons make a "
    "separate chat window, and the app restores those windows by itself at its next start. WinCraft does not edit "
    "another app's files or press its buttons (Principle 1, Never surprise the user). This needs a new link from "
    "Anthropic.</p>"
    "<p>Decided on 2026-12-14 in a Q&amp;A: the info line with no button; mini mode shows all chats with the info "
    "icon and its tooltip; no sign in the header. Approved on 2026-12-14: \"section 23 approved\".</p>"
    "<p>Built in 0.20.151 (commit f5f627f) with no differences from this design.</p>"
    "</section>"
)

anchor = "<section><h2>Rules</h2>"
assert page.count(anchor) == 1
page = page.replace(anchor, section + anchor, 1)
open(dst, "w", encoding="utf-8", newline="").write(page)
print("ok", len(page.encode("utf-8")))
