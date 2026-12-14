"""Add section 21, the "Always keep" mark, to ClaudeDeck.dc.html.

Usage: python -I make_claudedeck_keep.py <in.html> <out.html>
Input is the v77 page. The section goes in before the "Rules" section.
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "21. An &quot;Always keep&quot; mark" not in page and "21. An \"Always keep\" mark" not in page, "section 21 is already in the page"


def mark(needle):
    m = re.search(r'<svg class="mk"(?:(?!</svg>).)*' + re.escape(needle) + r'(?:(?!</svg>).)*</svg>', page)
    assert m, needle
    return m.group(0)


MK = {
    "working": mark('stroke="var(--info)" stroke-opacity=".3"'),
    "done": mark('fill="var(--ok)"/><path d="M4 7.2'),
    "asks": mark("M7 1.5a5.3"),
    "stopped": mark('rx="1.5" fill="var(--dis)"'),
    "cold": mark("M7 1.5v11M2.2 4.2l9.6 5.6"),
}

CSS = """
.kp{flex:none;display:inline-flex;align-items:center}
.atag{flex:none;font-size:12px;line-height:14px;color:var(--text2);border:1px solid var(--border);border-radius:3px;padding:0 4px}
.mi.kon{background:var(--hover)}
.khov{background:var(--raised);border:1px solid var(--border);border-radius:8px;padding:8px 10px;width:330px;box-shadow:0 8px 24px rgba(0,0,0,.5);color:var(--text);font-size:12px;line-height:18px}
.khov b{font-size:13px}
.khov .g{color:var(--text2)}
"""
page = page.replace("</style>", CSS + "</style>", 1)

BOOK = ('<span class="kp" title="Always kept"><svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">'
        '<path d="M3 1.5h6v9.2L6 8.6 3 10.7z" fill="none" stroke="var(--text2)" stroke-width="1.3" '
        'stroke-linejoin="round"/></svg></span>')
ATAG = '<span class="atag">archived</span>'


def chev(open_, size=12):
    rot = "0" if open_ else "-90"
    return (f'<svg width="{size}" height="{size}" viewBox="0 0 10 10" style="transform:rotate({rot}deg);flex:none" '
            'aria-hidden="true"><path d="M2 3.5l3 3 3-3" fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg>')


# group name, [(name, branch, status, time, last line, kept, archived)]
GROUPS = [
    ("F1os-Agentic Systems", [
        ("F1os Fable Session", "f1-code-review", "working", "3 min", "Last: bringing the home1 work back to the PC", False, False),
        ("F1OS design", "vibrant-gates", "cold", "6 days", "Last: I fixed the task list in docs/my-tasks.md", True, False),
    ]),
    ("verdict_ai_code", [
        ("VerdictAI - UA Legal AI platform", "main", "working", "4 h", "Runs 4 jobs on home1", False, False),
        ("Court data import", "verdict-data", "stopped", "19 days", "Last: the 2019 decisions are in the database", True, True),
    ]),
    ("Other Sessions", [
        ("WinCraft design", "design", "asks", "2 min", "Which look should the keep mark use?", False, False),
    ]),
]
COLD = [
    ("AgentSKU design", "main", "3 days", "Last: the product photos need no new work"),
    ("Agentic Shop Test", "main", "5 days", "Last: stock and prices in the apple feed"),
]


def row(name, branch, status, tm, last, kept=False, archived=False):
    lead = '<span style="width:10px;flex:none"></span>' + MK[status]
    extra = (BOOK if kept else "") + (ATAG if archived else "")
    return (f'<div class="row two">{lead}<div class="body" style="min-width:0;flex:1"><div class="l1">'
            f'<span class="nm">{name}</span>{extra}<span class="tag">{branch}</span><span class="tm">{tm}</span></div>'
            f'<div class="t2">{last}</div></div></div>')


def deck(theme, open_cold=True, width=380):
    out = []
    for i, (gname, chats) in enumerate(GROUPS):
        cls = "gh2" + ("" if i == 0 else " ln")
        out.append(f'<div class="{cls}">{chev(True)}<span>{gname}</span><span class="gc">{len(chats)}</span></div>')
        out += [row(*c) for c in chats]
    rows = "".join(row(n, b, "cold", t, l) for n, b, t, l in COLD) if open_cold else ""
    out.append(f'<div class="shelf"><div class="ch">{chev(open_cold)}{MK["cold"]}<span>Cold chats</span>'
               f'<span class="gc">{len(COLD)} chats · 3 – 5 days</span></div>{rows}</div>')
    return (f'<div class="{theme} deck" style="width:{width}px"><div class="tabs"><span class="tab on">Chats</span>'
            f'<span class="tab">News</span><span class="tab">Servers</span><span class="tab">Stats</span></div>'
            f'<div class="list">{"".join(out)}</div></div>')


def menu(theme, kept):
    def mi(t, k="", cls=""):
        return f'<div class="mi{cls}"><span>{t}</span><span class="mk2">{k}</span></div>'
    keep = mi("Stop keeping", "K", " kon") if kept else mi("Always keep", "K", " kon")
    return (f'<div class="{theme} menu" style="width:250px">' + mi("Open the chat", "Enter")
            + mi("Show in the Claude app", "Ctrl+Enter") + mi("Pin to the top") + keep
            + mi("Add a note…", "N") + '<div class="msep"></div>' + mi("Hide this chat")
            + mi("Copy the name", "Ctrl+C") + mi("Rename the chat…", "F2") + "</div>")


def hover(theme):
    return (f'<div class="{theme} khov"><b>Court data import</b> · stopped · 19 days<br>'
            '<span class="g">verdict_ai_code · verdict-data</span><br>'
            '<span class="g">Always kept · archived in the Claude app</span><br>'
            'Last: the 2019 decisions are in the database.</div>')


def cap(text):
    return f'<div class="cap">{text}</div>'


section = (
    '<section><h2>21. An "Always keep" mark (approved 2026-12-14)</h2>'
    "<p>Asked on 2026-12-14: some chats should never go away from the list. Today a chat leaves the main list in two "
    "ways: after <b>Cold after (hours)</b> (48 h by default) it moves into the folded <b>Cold chats</b> area, and when "
    "the Claude app archives it, ClaudeDeck drops it completely. A new mark, <b>Always keep</b>, stops both. It is "
    "separate from <b>Pin to the top</b>, which only moves a chat to the top.</p>"
    "<p><b>The look:</b> a small grey bookmark (12 px, outline) right after the chat's name, tooltip \"Always kept\". "
    "After the Claude app archives a kept chat, a small grey <b>archived</b> tag (12 px text, thin border) follows "
    "the bookmark. The row itself stays normal: same name colour, same place in its group.</p>"
    "<p>In the drawings, <b>F1OS design</b> is kept and idle for 6 days, so without the mark it would be a cold chat. "
    "<b>Court data import</b> is kept and archived in the Claude app.</p>"
    '<div class="side">'
    f'<div>{cap("Dark: two kept chats, one archived")}{deck("dark")}</div>'
    f'<div>{cap("Light")}{deck("light")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">The menu and the hover panel</h3>'
    '<div class="side">'
    f'<div>{cap("Right-click a chat that is not kept")}{menu("dark", False)}</div>'
    f'<div>{cap("Right-click a kept chat")}{menu("dark", True)}</div>'
    f'<div>{cap("Hover a kept, archived chat")}{hover("dark")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">How it behaves</h3><ul>'
    "<li><b>Turn it on and off:</b> <b>Always keep</b> (<b>K</b>) in the chat's right-click menu, right after "
    "<b>Pin to the top</b> (or <b>Unpin</b>). On a kept chat the item reads <b>Stop keeping</b> (<b>K</b>). "
    "<b>K</b> on the picked chat does the same. No notice: the bookmark shows or goes at once.</li>"
    "<li><b>Where the item is:</b> also on forks of Claude app chats (after the open items, as forks have no "
    "Pin), on rows under the cold line, and on hidden chats (after <b>Show this chat</b>). <b>K</b> and the item "
    "work on server chats too, on the <b>Chats</b> and the <b>Servers</b> tab. The search hint stays "
    "\"N and 1–9 keep their keys\"; <b>K</b> keeps its key too.</li>"
    "<li><b>Never cold:</b> a kept chat stays in its group however long it is idle. <b>Cold after (hours)</b> does "
    "not apply to it. Its status mark and time still show the real state: past the cold time the mark turns blue, then gets the "
    "snowflake (in the drawing, 6 days). When you stop keeping a "
    "chat that is idle for longer than <b>Cold after (hours)</b>, it moves into <b>Cold chats</b> at the next refresh.</li>"
    "<li><b>Archived in the Claude app:</b> the chat stays listed, with the <b>archived</b> tag. The hover panel "
    "adds the line <b>Always kept · archived in the Claude app</b> after the project line. A click or <b>Enter</b> "
    "opens it with the Claude app's own link, the same as <b>Open the chat</b>. If it cannot be opened, a WinCraft "
    "balloon says: ClaudeDeck could not open \"{chat name}\": the Claude app archived it. Open it from the app's "
    "archive. When the app brings the chat back from the archive, the tag goes.</li>"
    "<li><b>Fewer menu items:</b> an archived or not-found chat has no <b>Show in the Claude app</b>, no Quick "
    "access items and no <b>Rename the chat…</b>.</li>"
    "<li><b>Gone completely</b> (default, say if wrong): when the Claude app deletes a kept chat, the row stays, with "
    "a grey <b>not found</b> tag in place of <b>archived</b>, so it never disappears without your word. A click shows "
    "the balloon: ClaudeDeck cannot find \"{chat name}\" in the Claude app. <b>Stop keeping</b> removes the row. The hover panel says <b>Always kept · not found in the Claude app</b>, "
    "and the palette line ends with <b>· not found</b>.</li>"
    "<li><b>Saved data is kept too:</b> the note, the group, the pin and the Quick access number of a kept chat are "
    "never dropped, also after 30 days out of the app's list.</li>"
    "<li><b>Which chats:</b> Claude app chats on this PC and chats on a server. A kept server chat stays on the "
    "<b>Servers</b> tab under its server's <b>Chats</b>, with the bookmark, and skips the 24 h drop and the cold "
    "fold there. Chats that run only in a terminal cannot be kept. Terminal forks and the grey stand-ins show no "
    "<b>Always keep</b> item; terminal forks are the only PC chats that still drop after 24 h.</li>"
    "<li><b>With Pin:</b> both can be on. A pinned kept chat sits at the top of its group with the bookmark.</li>"
    "<li><b>Hidden:</b> <b>Hide this chat</b> still works on a kept chat; it goes to the <b>{n} hidden chats</b> "
    "line and stays kept there.</li>"
    "<li><b>Palette</b> (default, say if wrong): kept chats are always listed under <b>ClaudeDeck chats</b>, also "
    "when archived; the line under the name ends with <b>· archived</b>.</li>"
    "<li><b>Mini mode</b> (default, say if wrong) shows no bookmark and no tag, like the context ring.</li>"
    "</ul>"
    "<p>Decided on 2026-12-14 in a Q&amp;A: the bookmark after the name, a normal row with an <b>archived</b> tag, "
    "the words <b>Always keep</b> / <b>Stop keeping</b> with <b>K</b>, and Claude app plus server chats. Approved on 2026-12-14: \"Approved, build it\".</p>"
    "</section>"
)

anchor = "<section><h2>Rules</h2>"
assert page.count(anchor) == 1
page = page.replace(anchor, section + anchor, 1)
open(dst, "w", encoding="utf-8", newline="").write(page)
print("ok", len(page.encode("utf-8")))
