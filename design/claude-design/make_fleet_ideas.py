"""Writes sections 31 to 33 (ideas of 2026-12-23, not built) into "Fleet.dc.html":
more rows in the left part, sub-sessions that are not in Fleet, the Roadmap tab.

Run from the repo root, after make_fleet_projects.py and before make_fleet_nav.py:
python -I -X utf8 design/claude-design/make_fleet_ideas.py
Safe to run twice: it replaces its own sections. All names are invented."""
import re
import runpy
from pathlib import Path

HERE = Path(__file__).parent
PAGE = HERE / "Fleet.dc.html"
two = runpy.run_path(str(HERE / "make_fleet_twopart.py"), run_name="part")
nine = runpy.run_path(str(HERE / "make_fleet_090.py"), run_name="part")
ASK, WORK, IDLE, DONE, FOLD = two["ASK"], two["WORK"], two["IDLE"], two["DONE"], two["FOLD"]
header, cap = two["header"], nine["cap"]
SHUT = FOLD.replace('style="flex:none"', 'style="flex:none;transform:rotate(-90deg)"')

CSS = """
.ix .gh2{height:30px}
.ix .row{min-height:0;height:22px;padding:3px 10px 0 12px;align-items:flex-start}
.ix .row.two{height:34px;min-height:0;padding:2px 10px 0 12px}
.ix .row.in{padding-left:40px}
.ix .row .tx{flex:1;min-width:0;font-size:12px;line-height:16px;color:var(--text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.ix.tight .gh2{height:24px}.ix.tight .gh2.ln{margin-top:4px}
.ix .fl{height:26px;display:flex;align-items:center;gap:7px;padding:0 10px;font-size:12px;color:var(--text2);border-top:1px solid var(--border)}
.ix .fl .r{margin-left:auto}
.ix .sdot{width:7px;height:7px;border-radius:50%;background:var(--ok);display:inline-block}
.ix .ttl{height:32px;display:flex;align-items:center;padding:0 4px 0 10px;border-bottom:1px solid var(--border);background:var(--panel)}
.ix .ttl .tab{height:31px;padding:0 9px}
.ixn{font-size:13px;color:#e1ad66;font-weight:600;margin:10px 0 0}
.out{height:24px;display:flex;align-items:center;gap:7px;padding:0 10px 0 40px;font-size:12px;color:var(--accent)}
.out .r{margin-left:auto;color:var(--text2)}
.ix .row.off{border:1px dashed var(--border);border-radius:4px;margin:2px 8px 2px 36px;height:38px;padding:3px 6px 0 8px}
.row.off .nm{font-weight:400;color:var(--text2)}
.ad{flex:none;align-self:center;height:22px;line-height:20px;padding:0 8px;border:1px solid var(--accent);border-radius:4px;font-size:12px;color:var(--accent);white-space:nowrap}
.ad.q{border-color:var(--border);color:var(--text2)}
.fmg{padding:4px 24px 28px}
.fmg h4,.rmp h4{font-size:15px;font-weight:600;margin:22px 0 4px;color:var(--text)}
.fmg h4 span,.rmp h4 span{font-weight:400;color:var(--text2);font-size:13px;margin-left:8px}
.fmr{display:flex;align-items:center;gap:12px;min-height:52px;border-top:1px solid var(--border)}
.fmr .g{flex:1;min-width:0}.fmr .g b{display:block;font-size:14px;font-weight:600}
.fmr .g small{display:block;font-size:13px;line-height:18px;color:var(--text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.fmr .w{width:74px;flex:none;text-align:right;font-size:13px;color:var(--text2)}
.fmr.pick{background:var(--sel);box-shadow:inset 0 0 0 1px var(--accent);border-radius:4px;padding:0 8px;margin:0 -8px}
.rmp{padding:4px 24px 28px}
.rmn{border:1px solid var(--accent);border-radius:8px;padding:14px 16px;margin-top:14px;background:var(--sel)}
.rmn .h{font-size:12px;color:var(--accent);font-weight:600}
.rmn .n{font-size:18px;font-weight:600;margin:2px 0 4px;color:var(--text)}
.rmn p{margin:0;font-size:14px;line-height:20px;color:var(--text2);max-width:none}
.rmt{list-style:none;padding:0;margin:10px 0 0;font-size:14px}.rmt li{min-height:26px;display:flex;gap:9px;align-items:center;color:var(--text)}
.rmt i{width:14px;height:14px;border:1px solid var(--text2);border-radius:3px;font-style:normal;font-size:12px;line-height:12px;text-align:center;flex:none}
.rmt .y{color:var(--text2)}.rmt .y i{border-color:var(--ok);color:var(--ok)}
.rml{display:flex;gap:8px;align-items:stretch;margin-top:8px}
.rms{flex:1;min-width:0;border:1px solid var(--border);border-radius:6px;padding:8px 10px;font-size:13px;line-height:18px;color:var(--text)}
.rms small{display:block;font-size:12px;color:var(--text2)}
.rms.dn{border-color:color-mix(in srgb,var(--ok) 55%,transparent)}.rms.dn small{color:var(--ok)}
.rms.nw{border:2px solid var(--accent);padding:7px 9px}.rms.nw small{color:var(--accent)}
.rmb{height:5px;border-radius:3px;background:color-mix(in srgb,var(--text2) 22%,transparent);margin-top:7px;overflow:hidden}.rmb i{display:block;height:100%;background:var(--accent)}
.ixt{border-collapse:collapse;font-size:14px;margin:12px 0 4px;color:#f3f2f2}.ixt td,.ixt th{border-top:1px solid #444141;padding:8px 18px 8px 0;text-align:left;vertical-align:top;font-weight:400}.ixt th{color:#bab6b6;font-size:13px}
"""

ROWS = [
    ("Favorites", [(WORK, "Garden shop", "4 min", "The photo page passed its review. Merging it now.", 0),
                   (IDLE, "Garden shop design", "13 h", "Idle · The new icons are on the page.", 1),
                   (WORK, "Law library", "8 min", "Running the tests", 0),
                   (WORK, "News desk", "6 h", "Job · Runs on server 2: news agents", 0),
                   (IDLE, "City news site", "3 h", "Idle · The privacy page is corrected.", 1),
                   (IDLE, "Power alerts", "5 d", "Idle · The night run is done.", 0),
                   (IDLE, "Job search", "7 h", "Idle · The salary check is set.", 0),
                   (IDLE, "Review reader", "1 d", "Idle", 0),
                   (IDLE, "Workshop app", "12 h", "Idle · Your answer about fabric prices is saved.", 0),
                   (IDLE, "Workshop design", "13 h", "Idle · Nothing needs a correction.", 1)]),
    ("New", [(IDLE, "3D room planner", "1 d", "Idle · Both labels are checked.", 0),
             (IDLE, "Family tree", "6 d", "Idle", 0),
             (IDLE, "Quest game", "1 d", "Idle · The reader works.", 0),
             (WORK, "Document helper", "1 d", "Job · Runs 6 jobs on server 1", 0),
             (IDLE, "Talking pictures", "1 d", "Idle · The board has no new cards.", 0),
             (IDLE, "Clone plan", "1 d", "Idle", 0),
             (ASK, "Sewing patterns", "21 min", "Which of the two sizes is right?", 0)]),
    ("Other", [(IDLE, "Tray tools", "2 h", "Idle · The new version is out.", 0),
               (IDLE, "Tray tools design", "2 h", "Idle · Section 30 is up to date.", 1)]),
    ("Service", [(IDLE, "My website", "17 h", "Idle · The page and its demo are live.", 0),
                 (IDLE, "Settings and skills", "16 h", "Idle · No new cards.", 0),
                 (WORK, "Home servers", "1 d", "Job · Runs 2 jobs on server 1", 0),
                 (IDLE, "PC setup", "7 h", "Idle · That message is from my restart.", 0),
                 (IDLE, "Template library", "4 d", "Idle · The change is in the library.", 0)]),
]


def rows(kind, only=None):
    out = ""
    for at, (name, chats) in enumerate(ROWS if only is None else ROWS[only:only + 1]):
        out += two["group"](name, len(chats), at > 0)
        for mark, chat, time, text, fork in chats:
            one = kind == "one" or (kind == "quiet" and mark == IDLE)
            inner = " in" if fork else ""
            if one:
                line = "" if text == "Idle" or kind == "quiet" else text.replace("Idle · ", "")
                out += (f'<div class="row{inner}">{mark}<span class="nm" style="flex:none;max-width:60%;line-height:16px">{chat}</span>'
                        f'<span class="tx">{line}</span><span class="tm" style="margin-left:0">{time}</span></div>')
            else:
                out += (f'<div class="row two{inner}">{mark}<div class="body"><div class="l1"><span class="nm">{chat}</span>'
                        f'<span class="tm">{time}</span></div><div class="t2" style="margin-top:0">{text}</div></div></div>')
    return out


def tabs(more=""):
    n = lambda k: f'<span class="wtn">{k}</span>'
    return ('<span class="tab on">Chats</span>'
            f'<span class="tab" style="white-space:nowrap">Waits for you{n(1)}</span><span class="tab">Tasks{n(9)}</span>'
            f'<span class="tab">News</span><span class="tab">Servers</span><span class="tab">Stats</span>{more}')


def pane(theme, kind, free):
    if free:
        top = f'<div class="ttl">{two["brand"](True, False)}{tabs()}</div>'
        end = (f'<div class="fl" style="margin-top:6px">{SHUT}<span style="color:var(--info)">Cold chats 2</span>'
               '<span class="r">Add a chat… 118</span></div>'
               '<div class="fl"><span class="sdot"></span>server 1 · 9 jobs<span class="sdot" style="margin-left:14px"></span>server 2 · 3'
               '<span class="sdot" style="margin-left:14px"></span>server 3 · 2</div>')
    else:
        top = ('<div class="hdr">' + two["brand"](True, True) + f'</div><div class="tabs">{tabs()}</div>')
        server = lambda n, j: (f'<div class="fl" style="height:28px;border:0">server {n} <span class="sdot"></span><span class="r">{j} jobs from 2 PC chats</span></div>')
        end = (f'<div class="fl" style="margin-top:12px;height:30px;border-top-width:2px">{SHUT}<span style="color:var(--info)">Cold chats</span><span class="r">2 chats</span></div>'
               f'<div class="fl" style="border-top-style:dashed">{SHUT}Add a chat… (118 not shown)</div><div style="height:12px"></div>'
               + server(1, 9) + server(2, 3) + server(3, 2))
    return (f'<div class="{theme} deck ix{" tight" if free else ""}" data-m="{kind}{int(free)}" style="width:456px">{top}'
            f'<div class="list" style="padding:4px 0 0">{rows(kind)}</div>{end}</div>')


SPACE = (
    '<section data-part="idea-space"><h2>31. More rows in the left part (idea, for your pick)</h2>'
    '<p>Your screenshot has 24 chats in 4 groups and 3 servers. The same list is drawn here three times, with invented names, in the real row sizes.</p>'
    '<h3 style="margin-top:26px">31a. The same 24 chats, three ways</h3><div class="side" style="gap:24px;flex-wrap:nowrap">'
    + cap("Now: @two0@ px high", pane("dark", "two", False))
    + cap("Step 1, less empty space: @two1@ px", pane("dark", "two", True))
    + cap("Step 2, one line for each chat: @one1@ px", pane("dark", "one", True)) + "</div>"
    '<p><b>Step 1</b> takes nothing away. The tabs move up into the title bar, a group name is 24 px high (now 30), '
    '"Cold chats" and "Add a chat" share one line, and the servers share one line.</p>'
    '<p><b>Step 2</b> puts the text after the name. The word "Idle" goes, because the round mark says it. '
    'A long text is cut sooner, and the right part shows it in full. A row has the same height in every status, so nothing jumps.</p>'
    '<h3 style="margin-top:34px">31b. Another way: only quiet chats on one line</h3>'
    '<p>A chat that works or asks keeps two lines, so its text has more room. The catch: when a chat starts or stops, all rows under it move by 12 px. '
    'That is why I would take step 2 and not this one.</p>'
    '<div class="side"><div class="dark deck ix tight" style="width:420px"><div class="list">' + rows("quiet", 1) + '</div></div>'
    '<div class="light deck ix tight" style="width:420px"><div class="list">' + rows("one", 1) + '</div></div></div>'
    '<p>Left: this other way. Right: step 2, in light.</p></section>')


def chat(mark, name, time, text, fork=False, picked=False):
    return (f'<div class="row two{" in" if fork else ""}{" selrow" if picked else ""}">{mark}<div class="body"><div class="l1"><span class="nm">{name}</span>'
            f'<span class="tm">{time}</span></div><div class="t2" style="margin-top:0">{text}</div></div></div>')


def outside(mark, name, time, text):
    return (f'<div class="row two off">{mark}<div class="body"><div class="l1"><span class="nm">{name}</span><span class="tm">{time}</span></div>'
            f'<div class="t2" style="margin-top:0">{text}</div></div><span class="ad">Add</span></div>')


def family(opened, picked=False):
    line = (f'<div class="out">{FOLD if opened else SHUT}3 more, not in Fleet<span class="r">1 quiet for 6 days</span></div>')
    more = (outside(DONE, "Fix the feed import", "2 h", "Done, not seen · The feed import works again.")
            + outside(IDLE, "Try a new search", "1 d", "Idle · Two ways are compared.")
            + outside(IDLE, "Price check", "6 d", "Idle · It asked which shop to take first.")) if opened else ""
    return (chat(WORK, "Garden shop", "4 min", "Merging the photo page", picked=picked)
            + chat(IDLE, "Garden shop design", "13 h", "Idle · The new icons are on the page.", True) + line + more)


def member(mark, name, kind, text, age, *buttons, pick=False):
    ends = "".join(f'<span class="ad{" q" if at else ""}">{b}</span>' for at, b in enumerate(buttons))
    return (f'<div class="fmr{" pick" if pick else ""}">{mark}<div class="g"><b>{name}</b><small>{kind} · {text}</small></div>'
            f'<span class="w">{age}</span>{ends}</div>')


def top(name, on):
    tab = lambda word, count="": (f'<span class="tab{" on" if word == on else ""}">{word}{f"<span class=wtn>{count}</span>" if count else ""}</span>')
    return (f'<div class="p2h">{WORK}<span class="t">{name}</span><span class="p2b"><span class="nbtn">Open the chat<span class="p2k">Enter</span></span></span></div>'
            f'<div class="tabs" style="padding:0 14px">{tab("Stats")}{tab("Tasks", 1)}{tab("Sessions", 3)}{tab("Roadmap")}</div>')


SESSIONS = (top("Garden shop", "Sessions") + '<div class="fmg">'
            '<h4>Not in Fleet<span>3 that this chat started or that were forked from it</span></h4>'
            + member(DONE, "Fix the feed import", "Started by this chat", "The feed import works again.", "2 h", "Add to Fleet", "Open", "Not needed", pick=True)
            + member(IDLE, "Try a new search", "Fork", "Two ways are compared.", "1 d", "Add to Fleet", "Open", "Not needed")
            + member(IDLE, "Price check", "Started by this chat", "It asked which shop to take first.", "6 d", "Add to Fleet", "Open", "Not needed")
            + '<h4>In Fleet<span>1</span></h4>'
            + member(IDLE, "Garden shop design", "Fork", "The new icons are on the page.", "13 h", "Open")
            + '<h4>Same project folder, no link to this chat<span>1 · it may belong here</span></h4>'
            + member(IDLE, "Shop texts in English", "Opened by you", "Twelve texts are ready to read.", "4 d", "Add to Fleet", "Open", "Not needed")
            + f'<h4 style="font-weight:400;color:var(--text2);font-size:13px">{SHUT} 11 archived &nbsp;·&nbsp; {SHUT} 2 marked "Not needed"</h4>'
            '<p style="font-size:13px;color:var(--text2);margin-top:18px">Keys: ↑ ↓ pick a session · A adds it to Fleet · Enter opens it · N marks it "Not needed"</p></div>')


def window(theme, left, right):
    return (f'<div class="{theme} deck w2 ix" style="width:1420px;min-height:900px;border-radius:8px">'
            f'{header(False, True, words=True)}<div class="parts"><div class="lp" style="width:456px"><div class="tabs">{tabs()}</div>'
            f'<div class="list">{left}</div></div><div class="split"></div><div class="rp">{right}</div></div></div>')


REST = (two["group"]("Other", 3, True) + chat(IDLE, "Law library", "8 h", "Idle · Search answers in 0.4 s now.")
        + '<div class="out">' + SHUT + '1 more, not in Fleet</div>'
        + chat(IDLE, "News desk", "6 h", "Idle · The agents wait for the morning.") + chat(IDLE, "Power alerts", "5 d", "Idle · The night run is done."))

FAMILY = (
    '<section data-part="idea-family"><h2>32. Sub-sessions that are not in Fleet (idea, for your pick)</h2>'
    '<p>A sub-session is a chat that was forked from another chat or started by it. Fleet can already read who started whom, so it needs no guess. '
    'On 2026-12-23 this PC had 24 open sub-sessions, and your Fleet showed 7 of them.</p>'
    '<h3 style="margin-top:26px">32a. One line under the main chat, and a page "Sessions"</h3>'
    '<p><b>In the list:</b> one thin line under the main chat says how many are missing. A click opens them there, with a dashed frame and a button "Add". '
    'They stay out of your list and out of all counts until you add them.</p>'
    '<p><b>At the right:</b> a page "Sessions" shows the whole family of the picked chat. "Not needed" only takes a session off this page. It closes and deletes nothing.</p>'
    + window("dark", two["group"]("Favorites", 2) + family(True, True) + REST, SESSIONS)
    + '<h3 style="margin-top:34px">32b. The line in the list, close up</h3>'
    '<p>Folded, it costs 24 px, and only under a chat that has such sessions. The number goes away when you add them or mark them "Not needed".</p>'
    '<div class="side">'
    + cap("Folded, as you see it most of the time", '<div class="dark deck ix" style="width:420px"><div class="list">' + family(False) + "</div></div>")
    + cap("Open, light", '<div class="light deck ix" style="width:420px"><div class="list">' + family(True) + "</div></div>") + "</div>"
    '<h3 style="margin-top:34px">32c. So that you do not forget one</h3>'
    '<p>One line at the end of the list collects the forgotten ones of all chats: not in Fleet and quiet for 3 days or more. '
    'A click shows them, each with the name of its main chat. No card pops up and nothing makes a sound. '
    'A sub-session that asks you something comes into the list by itself, as it does today.</p>'
    '<div class="side">'
    + cap("The line, and what a click shows", '<div class="dark deck ix" style="width:420px"><div class="list">'
          f'<div class="fl" style="color:var(--accent)">{FOLD}2 forgotten sub-sessions<span class="r">quiet for 3 days or more</span></div>'
          + outside(IDLE, "Price check", "6 d", "From Garden shop · It asked which shop to take first.")
          + outside(IDLE, "Old court codes", "9 d", "From Law library · The table is ready to merge.")
          + f'<div class="fl" style="margin-top:6px">{SHUT}Add a chat… (118 not shown)</div></div></div>') + "</div></section>")


def stage(name, note, kind="", share=None):
    bar = f'<div class="rmb"><i style="width:{share}%"></i></div>' if share is not None else ""
    return f'<div class="rms {kind}">{name}<small>{note}</small>{bar}</div>'


ROADMAP = (top("Garden shop", "Roadmap") + '<div class="rmp">'
           '<div class="p2r" style="margin-top:12px"><span style="width:auto">From docs/roadmap.md, changed today at 14:20</span>'
           '<span class="p2b"><span class="ad">Open the board</span><span class="ad q">Open the file</span></span></div>'
           '<div class="rmn"><div class="h">YOU ARE HERE</div><div class="n">Stage 4: Orders from the site</div>'
           '<p>A buyer can order without a phone call, and the shop sees the order at once.</p>'
           '<ul class="rmt"><li class="y"><i>✓</i>An order from the site is in the list within 10 seconds</li>'
           '<li class="y"><i>✓</i>The buyer gets an e-mail with the order</li><li><i></i>The delivery price is right for 20 test addresses</li>'
           '<li><i></i>One real order is sent and paid</li></ul></div>'
           '<h4>Track 1: The shop<span>3 of 6 stages done</span></h4><div class="rml">'
           + stage("1 First pages", "Done", "dn") + stage("2 Catalog", "Done", "dn") + stage("3 Photos", "Done", "dn")
           + stage("4 Orders", "Now · 2 of 4", "nw", 50) + stage("5 Reviews", "Planned") + stage("6 English site", "Later")
           + '</div><h4>Track 2: Agents do the daily work<span>1 of 4 stages done</span></h4><div class="rml">'
           + stage("A1 Reads", "Done", "dn") + stage("A2 Changes", "Now · 1 of 3", "nw", 33) + stage("A3 Risky steps ask you", "Planned")
           + stage("A4 Night runs", "Later")
           + '</div><div class="p2g" style="padding:0"><div><h4>Next for the agents<span>10 ready</span></h4><ul class="rmt">'
           '<li>Q14 Delivery prices for villages</li><li>Q15 The e-mail for a cancelled order</li><li>Q16 Test the payment page</li></ul></div>'
           '<div><h4>The stage waits for you<span>1 task</span></h4><ul class="rmt"><li style="color:var(--accent)">12. Place one real order</li></ul></div></div></div>')

ROAD = (
    '<section data-part="idea-roadmap"><h2>33. A Roadmap page at the right (idea, for your pick)</h2>'
    '<p>Fleet draws the roadmap by itself from the file docs/roadmap.md of the project. The page is new each time the file changes, works without the internet, '
    'and also works for projects that have no board. "Open the board" opens the real board in your browser.</p>'
    '<h3 style="margin-top:26px">33a. The Roadmap page of the picked chat</h3>'
    + window("dark", two["group"]("Favorites", 2) + family(False, True) + REST, ROADMAP)
    + '<h3 style="margin-top:34px">33b. Why not the board itself inside Fleet</h3>'
    '<table class="ixt"><tr><th></th><th>Fleet draws it (my pick)</th><th>The board\'s own page inside Fleet</th></tr>'
    '<tr><td>What you see</td><td>Stages, points, next tasks, your tasks</td><td>Exactly the board</td></tr>'
    '<tr><td>Sign-in</td><td>None</td><td>You sign in to claude.ai inside Fleet</td></tr>'
    '<tr><td>Internet</td><td>Not needed</td><td>Needed. Principle 2 of Fleet\'s constitution would have to change</td></tr>'
    '<tr><td>Speed and memory</td><td>As fast as the page Tasks</td><td>Loads a whole web browser part</td></tr>'
    '<tr><td>Projects</td><td>All that have docs/roadmap.md</td><td>Only those that have a board</td></tr></table></section>')

SIZES = {"@two0@": "", "@two1@": "", "@one1@": ""}


def sections():
    """The heights in 31a are measured in a browser and written here."""
    text = SPACE
    for key, value in zip(SIZES, MEASURED):
        text = text.replace(key, value)
    return text + FAMILY + ROAD


MEASURED = ("1186", "1020", "732")

if __name__ == "__main__":
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="idea-[a-z]+">.*?</section>', "", page, flags=re.S)
    page = re.sub(r"/\*ideas\*/.*?/\*end ideas\*/", "", page, flags=re.S)
    page = page.replace("</style>", "/*ideas*/" + CSS + "/*end ideas*/</style>", 1)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    PAGE.write_text(page[:rules] + sections() + page[rules:], encoding="utf8", newline="\n")
