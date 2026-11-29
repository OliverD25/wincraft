"""Add section 19, search in ClaudeDeck, to ClaudeDeck.dc.html.

Usage: python -I make_claudedeck_search.py <in.html> <out.html>
Input is the v64 page (it has the CSS of sections 17 and 18). The section goes in before "Rules".
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "19. Search in ClaudeDeck" not in page, "section 19 is already in the page"
assert ".shelf{" in page and ".nt{" in page, "needs the CSS of sections 17 and 18"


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
.sbox{display:flex;align-items:center;gap:7px;margin:6px 8px 4px;height:30px;padding:0 8px;border:1px solid var(--border);
  border-bottom:2px solid var(--accent);border-radius:4px;background:var(--panel);font-size:13px;color:var(--text)}
.sbox.idle{border-bottom:1px solid var(--border)}
.sbox .ph{color:var(--dis)}
.sbox .cr{width:1px;height:15px;background:var(--text);margin-left:-6px}
.sbox .sh{margin-left:auto;font-size:12px;color:var(--text2);white-space:nowrap}
.sbox .sx{display:flex;color:var(--text2)}
.stabs{display:flex;align-items:center;gap:7px;height:30px;padding:0 8px;border-bottom:2px solid var(--accent);
  background:var(--panel);font-size:13px;color:var(--text)}
.stabs .sh{margin-left:auto;font-size:12px;color:var(--text2);white-space:nowrap}
.qm{background:color-mix(in srgb,var(--accent) 32%,transparent);color:var(--text)}
.pal .p1 u{text-decoration:underline;text-underline-offset:2px}
.nomatch{padding:22px 16px 26px;text-align:center;font-size:13px;color:var(--text2)}
.nomatch b{color:var(--text);font-weight:600}
.ntag{flex:none;font-size:12px;color:var(--text2);padding:0 5px;border:1px solid var(--border);border-radius:4px;height:16px;
  display:inline-flex;align-items:center;gap:3px}
.pal{border:1px solid var(--border);border-radius:8px;overflow:hidden;background:var(--win);color:var(--text);
  box-shadow:0 8px 28px rgba(0,0,0,.45);font-size:13px}
.pal .pin{display:flex;align-items:center;gap:10px;height:44px;padding:0 14px;border-bottom:1px solid var(--border);font-size:15px}
.pal .pgh{font-size:12px;font-weight:600;color:var(--text2);padding:8px 14px 4px}
.pal .pr{display:flex;align-items:center;gap:10px;padding:6px 14px;min-height:40px;box-sizing:border-box}
.pal .pr.sel{background:var(--sel);box-shadow:inset 3px 0 0 var(--accent)}
.pal .pr .pt{flex:1;min-width:0}
.pal .pr .p1{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pal .pr .p2{font-size:12px;color:var(--text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pal .pr .pa{font-size:12px;color:var(--text2);white-space:nowrap}
.kc{display:inline-block;font-size:12px;padding:0 5px;border:1px solid var(--border);border-bottom-width:2px;border-radius:4px;
  color:var(--text2);margin-left:4px}
"""
page = page.replace("</style>", CSS + "</style>", 1)

LOUPE = ('<svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="var(--text2)" stroke-width="1.6" '
         'stroke-linecap="round" aria-hidden="true" style="flex:none"><circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14"/></svg>')
XBTN = ('<span class="sx" title="Clear the search (Esc)"><svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">'
        '<path d="M3 3l6 6M9 3l-6 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg></span>')
ICON = ('<svg class="nicon" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2.2" '
        'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15.5 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14'
        'a2 2 0 0 0 2-2V8.5z"/><path d="M15 3v5a1 1 0 0 0 1 1h5"/></svg>')
TREE = ('<span class="ind tree" style="width:14px"><span class="vl" style="left:6px;top:0;bottom:calc(100% - 11px)"></span>'
        '<span class="hl" style="left:6px;top:11px;width:7px"></span></span>')


def chev(open_, size=12):
    rot = "0" if open_ else "-90"
    return (f'<svg width="{size}" height="{size}" viewBox="0 0 10 10" style="transform:rotate({rot}deg);flex:none" '
            'aria-hidden="true"><path d="M2 3.5l3 3 3-3" fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg>')


def hi(text, q):
    if not q:
        return text
    return re.sub("(" + re.escape(q) + ")", r'<span class="qm">\1</span>', text, flags=re.I)


# group, project, [(name, branch, status, time, last, note, fork)]
GROUPS = [
    ("F1os-Agentic Systems", "f1os", [
        ("F1os Fable Session", "f1-code-review", "working", "3 min", "Last: bringing the home1 work back to the PC", "", False),
        ("F1OS design", "vibrant-gates", "done", "1 day", "Last: I fixed the task list in docs/my-tasks.md", "", True),
    ]),
    ("verdict_ai_code", "verdict-ai", [
        ("VerdictAI - UA Legal AI platform", "main", "working", "4 days", "Runs 4 jobs on home1", "", False),
        ("VerdictAI - Design Chat", "main", "done", "1 day", "Last: the design pages are up to date", "", True),
    ]),
    ("Other Sessions", "", [
        ("NewsroomCMS", "folder-move", "working", "3 h", "Thinking", "Check the verdict search after the deploy", False),
        ("WinCraft design", "design", "asks", "2 min", "Which option should the search use?", "", False),
        ("Court data import", "main", "done", "3 h", "Last: 1,240 new decisions loaded", "", False),
    ]),
]
PROJECT_OF = {"Court data import": "verdict-data"}
COLD = [
    ("Verdict law search", "search", "2 days", "Last: the search ranks newer decisions first", ""),
    ("AgentSKU design", "main", "1 day", "Last: the product photos need no new work", ""),
    ("Projects Administration", "main", "3 days", "Last: all 4 domains are active on Cloudflare", ""),
]


def row(chat, q, note_style="line", sel=False):
    name, branch, status, tm, last, note, fork = chat
    lead = (TREE if fork else "") + '<span style="width:10px;flex:none"></span>' + MK[status]
    tag = hi(branch, q)
    proj = PROJECT_OF.get(name, "")
    if q and q.lower() not in name.lower() and proj and q.lower() in proj.lower():
        tag = hi(proj, q)
    extra = ""
    if q and note and q.lower() in note.lower():
        if note_style == "line":
            extra = f'<div class="nt">{ICON}<span>{hi(note, q)}</span></div>'
        else:
            extra = ""
    elif note:
        extra = f'<div class="nt">{ICON}<span>{note}</span></div>'
    chip = ""
    if note_style == "tag" and q and note and q.lower() in note.lower():
        chip = f'<span class="ntag">{ICON}in the note</span>'
    style = ' style="background:var(--sel)"' if sel else ""
    return (f'<div class="row two"{style}>{lead}<div class="body" style="min-width:0;flex:1"><div class="l1">'
            f'<span class="nm">{hi(name, q)}</span>{chip}<span class="tag">{tag}</span><span class="tm">{tm}</span></div>'
            f'<div class="t2">{last}</div>{extra}</div></div>')


def matches(chat, gname, q, project=""):
    name, branch, status, tm, last, note, fork = chat
    hay = [name, note, gname, project, PROJECT_OF.get(name, "")]
    return any(q.lower() in h.lower() for h in hay if h)


def chats_list(q, cold_open=True, note_style="line", first_sel=True):
    out, first, n = [], True, 0
    for i, (gname, project, chats) in enumerate(GROUPS):
        hits = [c for c in chats if not q or matches(c, gname, q, project)]
        if not hits:
            continue
        cls = "gh2" + ("" if first else " ln")
        out.append(f'<div class="{cls}">{chev(True)}<span>{hi(gname, q)}</span><span class="gc">{len(hits)}</span></div>')
        for c in hits:
            out.append(row(c, q, note_style, sel=first_sel and n == 0))
            n += 1
        first = False
    ch = [(c[0], c[1], "cold", c[2], c[3], c[4], False) for c in COLD]
    hits = [c for c in ch if not q or matches(c, "", q)]
    if hits:
        rows = "".join(row(c, q, note_style) for c in hits) if cold_open else ""
        out.append(f'<div class="shelf"><div class="ch">{chev(cold_open)}{MK["cold"]}<span>Cold chats</span>'
                   f'<span class="gc">{len(hits)} {"chat" if len(hits) == 1 else "chats"} · 2 days</span></div>{rows}</div>')
        n += len(hits)
    return "".join(out), n


TOTAL = sum(len(g[2]) for g in GROUPS) + len(COLD)


def box(q, hint=None, idle=False):
    if q:
        inner = f'<span>{q}</span><span class="cr"></span>'
    else:
        inner = '<span class="cr" style="margin-left:0"></span><span class="ph" style="white-space:nowrap">Search chats</span>'
    h = hint if hint is not None else ""
    return (f'<div class="sbox{" idle" if idle else ""}">{LOUPE}{inner}<span class="sh">{h}</span>'
            f'{XBTN if q else ""}</div>')


def tabs(icon="on", tip=False):
    if icon is None:
        btn = ""
    else:
        st = ("background:color-mix(in srgb,var(--accent) 18%,transparent)" if icon == "on"
              else "background:var(--hover)" if icon == "hover" else "")
        tipbox = ('<span style="position:absolute;right:0;top:30px;z-index:2;white-space:nowrap;font-size:12px;'
                  'padding:3px 8px;border:1px solid var(--border);border-radius:4px;background:var(--raised);'
                  'color:var(--text)">Search chats (Ctrl+F)</span>') if tip else ""
        btn = (f'<span title="Search chats (Ctrl+F)" style="position:relative;margin-left:auto;align-self:center;width:26px;'
               f'height:24px;border-radius:4px;display:flex;align-items:center;justify-content:center;{st}">'
               f'{LOUPE}{tipbox}</span>')
    return ('<div class="tabs"><span class="tab on">Chats</span><span class="tab">News</span>'
            f'<span class="tab">Servers</span><span class="tab">Stats</span>{btn}</div>')


def closed_deck(theme, hover=False):
    lst, _ = chats_list("", cold_open=False, first_sel=False)
    return deck(theme, tabs("hover" if hover else "off", tip=hover) + f'<div class="list">{lst}</div>')


def deck(theme, body, width=380):
    return f'<div class="{theme} deck" style="width:{width}px">{body}</div>'


def cap(text):
    return f'<div class="cap">{text}</div>'


def search_deck(theme, q, cold_open=True, note_style="line", option="A"):
    lst, n = chats_list(q, cold_open, note_style)
    hint = f"{n} of {TOTAL}"
    if option == "A":
        top = tabs() + box(q, hint)
    else:
        top = (f'<div class="stabs">{LOUPE}<span>{q}</span><span class="cr" style="width:1px;height:15px;'
               f'background:var(--text);margin-left:-6px"></span><span class="sh">{hint} · Esc</span>{XBTN}</div>')
    return deck(theme, top + f'<div class="list">{lst}</div>')


def empty_deck(theme):
    lst, _ = chats_list("", cold_open=False, first_sel=False)
    hint = 'N and 1–9 keep their keys'
    return deck(theme, tabs() + box("", hint) + f'<div class="list">{lst}</div>')


def none_deck(theme):
    q = "zeta"
    body = (tabs() + box(q, f"0 of {TOTAL}") +
            f'<div class="nomatch">No chat matches <b>“{q}”</b>.<br>Esc clears the search.'
            '<br><span style="font-size:12px">Hidden chats and server chats are not searched.</span></div>')
    return deck(theme, body)


def palette(theme):
    q = "verd"
    rows = [
        ("VerdictAI - UA Legal AI platform", "win", "verdict_ai_code · working · 4 days", "Bring to front", True),
        ("VerdictAI - Design Chat", "win", "verdict_ai_code · done · 1 day", "Bring to front", False),
        ("Verdict law search", "spark", "Cold chats · idle · 2 days", "Opens the chat", False),
    ]
    win = ('<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" style="flex:none"><rect x="1.5" y="1.5" width="13" '
           'height="13" rx="3" fill="#d97757"/><path d="M8 4.2v7.6M4.7 6.1l6.6 3.8M4.7 9.9l6.6-3.8" stroke="#fff" '
           'stroke-width="1.3" stroke-linecap="round"/></svg>')
    spark = ('<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" style="flex:none"><path d="M8 2l1.3 3.7L13 7'
             'l-3.7 1.3L8 12l-1.3-3.7L3 7l3.7-1.3z" fill="none" stroke="var(--text2)" stroke-width="1.3" stroke-linejoin="round"/>'
             '<path d="M12.5 11.5l.5 1.3 1.3.5-1.3.5-.5 1.3-.5-1.3-1.3-.5 1.3-.5z" fill="var(--text2)"/></svg>')
    def ul(t):
        return re.sub("(" + re.escape(q) + ")", r"<u>\1</u>", t, flags=re.I)
    out = []
    for name, ic, line2, act, sel in rows:
        key = '<span class="kc">Enter</span>' if sel else ""
        out.append(f'<div class="pr{" sel" if sel else ""}">{win if ic == "win" else spark}<div class="pt"><div class="p1">{ul(name)}</div>'
                   f'<div class="p2">{line2}</div></div><span class="pa">{act}{key}</span></div>')
    return (f'<div class="{theme} pal" style="width:520px"><div class="pin">{LOUPE}<span>{q}</span>'
            '<span class="cr" style="width:1px;height:17px;background:var(--text);margin-left:-8px"></span></div>'
            '<div class="pgh">Best match</div>'
            '<div class="pr"><svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="3" width="12" height="10" rx="2" '
            'fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg><div class="pt"><div class="p1">'
            + ul("Verdict AI – Edge") + '</div><div class="p2">Window · Microsoft Edge</div></div><span class="pa">Switch to window</span></div>'
            '<div class="pgh">ClaudeDeck chats</div>' + "".join(out) + "</div>")


REC = '<span class="rec">Recommended</span>'

section = (
    '<section><h2>19. Search in ClaudeDeck (decided 2026-11-29: a search icon, then Option A)</h2>'
    "<p>Asked on 2026-11-29: “so I can click ctrl+f there and find session I have in mind and not look for it by eyes”. "
    "Decided in the Q&amp;A of 2026-11-29: the search looks at chat names, your notes on chats, and project and group "
    "names (not the text inside chats, not server chats). The results filter the Chats list in place. Ctrl+F or just "
    "typing opens a search box at the top of the Chats tab; Esc clears it. The palette (Alt+Space) finds ClaudeDeck "
    "chats too. The drawings search for “ver” in a list of 10 chats.</p>"

    + '<h3 style="margin-top:24px">Your pick: a small search icon, then the box of Option A</h3>'
    "<p>Asked on 2026-11-29: “lets make it small search icon but only when it opens it works like option A”. "
    "A small magnifier sits at the right end of the tab bar (26 × 24 px, in the grey of the tab names), so the list "
    "keeps its full height while you do not search. Resting the mouse on it lights it up and shows the tooltip "
    "<b>Search chats (Ctrl+F)</b>. A click on it, Ctrl+F, or typing a letter opens the box. While the box is open the "
    "icon stays lit in amber; a second click on it closes the box, as Esc does. The icon shows on the Chats tab only.</p>"
    '<div class="side">'
    f'<div>{cap("Closed: the icon at the right of the tabs")}{closed_deck("dark")}</div>'
    f'<div>{cap("Mouse on the icon, light")}{closed_deck("light", hover=True)}</div>'
    "</div>"
    + f'<h3 style="margin-top:24px">Option A: a search box under the tabs {REC}</h3>'
    "<p>The box opens as a new 30 px row under the tabs and pushes the list down. It has the Windows 11 text box look: "
    "a magnifier, an amber line at the bottom while it has the keyboard, the count of matches at the right (“5 of 10”) "
    "and a × that clears it. The tabs stay visible, so you still see where you are.</p>"
    '<div class="side">'
    f'<div>{cap("Ctrl+F or a click on the icon: the empty box with its hint")}{empty_deck("dark")}</div>'
    f'<div>{cap("“ver”, dark, cold chats open")}{search_deck("dark", "ver")}</div>'
    f'<div>{cap("“ver”, light, cold chats folded")}{search_deck("light", "ver", cold_open=False)}</div>'
    "</div>"

    + '<h3 style="margin-top:28px">Option B: the box takes the place of the tabs</h3>'
    "<p>While you search, the tab bar becomes the search box, so the list does not move down. Esc brings the tabs "
    "back. It saves 30 px, but you lose the tabs and their counts while you search. A match in a note shows as a "
    "small “in the note” tag after the name instead of the note line.</p>"
    '<div class="side">'
    f'<div>{cap("“ver”, dark")}{search_deck("dark", "ver", note_style="tag", option="B")}</div>'
    "</div>"

    + '<h3 style="margin-top:28px">What matches, and how it shows (both options)</h3><ul>'
    "<li><b>The chat name:</b> the matching letters get an amber background, as in the drawings.</li>"
    "<li><b>Your note:</b> the note line shows under the row (the note design of section 17) with its letters marked, "
    "so you see why the chat is there. In the drawing, “NewsroomCMS” matches only by its note.</li>"
    "<li><b>The group name:</b> the group name is marked and the whole group shows, as “verdict_ai_code” does.</li>"
    "<li><b>The project name:</b> the branch tag shows the project name instead, with its letters marked "
    "(“Court data import” matches only by its project “verdict-data”).</li>"
    "<li>Case does not matter, and the match can start anywhere in a word. Groups and the cold area shrink to their "
    "matches and keep their fold state; a group with no match is not shown. Group counts show the matches.</li>"
    "<li>Hidden chats and server chats are not searched. While there is text in the box, the server lines and "
    "server chats are left out of the list.</li>"
    "<li><b>Forks:</b> folded forks open, so a matching fork shows. A fork whose parent chat does not match shows at "
    "the top level of its group.</li>"
    "<li>The amber behind marked letters has square corners (as built in 0.20.147).</li></ul>"

    + '<h3 style="margin-top:28px">The keyboard</h3><ul>'
    "<li><b>Ctrl+F</b> opens the box and puts the keyboard in it. On another tab it switches to Chats first. With "
    "the box open, Ctrl+F selects its text.</li>"
    "<li><b>Typing a letter</b> while ClaudeDeck is in front opens the box with that letter in it. Two keys keep "
    "their job: <b>N</b> still adds a note to the picked chat, and <b>1–9</b> still jump to a chat. The empty box "
    "says so in its hint: “N and 1–9 keep their keys”. To search for a word that starts with N, press Ctrl+F first.</li>"
    "<li>Inside the box every key types, N and digits too.</li>"
    "<li><b>↑ ↓</b> move through the matches while the keyboard stays in the box. The first match is picked when the "
    "text changes. <b>Enter</b> opens the picked chat, as Enter on a row does today, and the search stays "
    "open so you can open the next match.</li>"
    "<li><b>Esc</b> clears the text and closes the box; the full list comes back with the same chat picked. "
    "The × does the same with the mouse.</li>"
    "<li>The search is not saved: after a restart the box is closed.</li></ul>"

    + '<h3 style="margin-top:28px">No matches</h3>'
    f'<div class="side"><div>{cap("Dark")}{none_deck("dark")}</div><div>{cap("Light")}{none_deck("light")}</div></div>'

    + '<h3 style="margin-top:28px">Mini mode</h3>'
    "<p>The search does not run inside the 30 px column: there is no room for text. Ctrl+F, or typing, in mini mode "
    "opens the full list with the search box, as the <b>Full list</b> button does. After Enter opens a chat, or "
    "after Esc, ClaudeDeck goes back to mini mode.</p>"

    + '<h3 style="margin-top:28px">The palette (Alt+Space)</h3>'
    "<p>A new group <b>ClaudeDeck chats</b>. The palette orders its groups by the best match, as it does for every "
    "group. It searches the same things as the box (names, notes, projects and groups). Each row has the window's own "
    "icon for an open chat, or the palette's sparkles mark for a closed chat. The typed letters are underlined, as on "
    "every palette row. The second line is “group · status · time” for every chat, for example “Cold chats · idle · "
    "2 days”. Enter on an open chat brings its window to "
    "the front (“Bring to front”). Enter on a chat whose window is closed opens it in the Claude app (“Opens the "
    "chat”, as QuickJump says for a closed Claude chat). A chat that is also an open window shows once, in this "
    "group. Rows show only while ClaudeDeck is switched on.</p>"
    f'<div class="side"><div>{cap("Dark")}{palette("dark")}</div><div>{cap("Light")}{palette("light")}</div></div>'

    + '<h3 style="margin-top:28px">My recommendation</h3>'
    "<p>Approved by you on 2026-11-29 (“Approved, build it”): the icon of your pick, then Option A. Option B stays "
    "here only as the option not taken. The box under the tabs is where Windows apps put a search, the tabs stay in view, and the note "
    "line tells you why a chat matched. The 30 px it takes is there only while you search.</p></section>"
)

anchor = "<section><h2>Rules</h2>"
assert page.count(anchor) == 1
page = page.replace(anchor, section + anchor, 1)
open(dst, "w", encoding="utf-8", newline="").write(page)
print("written", dst, len(page.encode("utf-8")), "bytes")
