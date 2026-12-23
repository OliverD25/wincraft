"""Writes section 27 (the two-part window) into "Fleet.dc.html".

Run from the repo root: python -I -X utf8 design/claude-design/make_fleet_twopart.py
Safe to run twice: it replaces its own section."""
import re
from pathlib import Path

PAGE = Path("design/claude-design/Fleet.dc.html")

CSS = """
.w2{display:flex;flex-direction:column}
.w2 .parts{display:flex;flex:1;min-height:0}
.w2 .lp{width:360px;flex:none;display:flex;flex-direction:column}
.w2 .split{width:1px;flex:none;background:var(--border)}
.w2 .rp{flex:1;min-width:0;display:flex;flex-direction:column}
.p2h{padding:12px 20px 8px;display:flex;align-items:center;gap:8px}
.p2h .t{font-size:18px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0}
.p2h .s{font-size:13px;color:var(--text2);white-space:nowrap}
.p2b{margin-left:auto;display:inline-flex;gap:8px;flex:none}
.p2k{font-size:12px;font-weight:400;margin-left:8px;opacity:.75}
.p2g{padding:4px 20px 20px;display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);column-gap:36px}
.p2g.one{grid-template-columns:minmax(0,1fr)}
.p2s{padding:14px 0 16px;border-top:1px solid var(--border)}
.p2s.f{border-top:0}
.p2s>b{display:block;font-size:13px;margin-bottom:8px}
.p2r{display:flex;gap:8px;font-size:13px;line-height:20px}
.p2r>span:first-child{width:104px;flex:none;color:var(--text2)}
.p2s .p2q{font-size:14px;line-height:20px;margin:0 0 10px;color:var(--text)}
.w2 .row.two{padding-bottom:3px}
.p2n{font-size:12px;color:var(--text2);line-height:17px;margin-top:6px}
.p2bar{height:8px;border-radius:4px;background:color-mix(in srgb,var(--text2) 22%,transparent);overflow:hidden;display:flex}
.p2bar i{display:block;height:100%}
.p2t{border-collapse:collapse;font-size:13px;width:100%;font-variant-numeric:tabular-nums}
.p2t td,.p2t th{padding:3px 0;text-align:right;font-weight:400}
.p2t th{font-size:12px;color:var(--text2)}
.p2t td:first-child,.p2t th:first-child{text-align:left}
.p2l{display:flex;gap:14px;flex-wrap:wrap;font-size:12px;color:var(--text2);margin-top:7px}
.p2l i{display:inline-block;width:8px;height:8px;border-radius:2px;margin-right:5px}
.p2c{display:flex;align-items:flex-end;gap:6px;height:46px;margin-top:12px}
.p2c i{flex:1;background:var(--accent);opacity:.55;border-radius:2px 2px 0 0}
.p2c i:last-child{opacity:1}
.p2x{display:flex;gap:6px;font-size:12px;color:var(--text2);margin-top:3px}
.p2x span{flex:1;text-align:center}
.p2d{display:flex;height:16px;border-radius:3px;overflow:hidden;background:color-mix(in srgb,var(--text2) 16%,transparent)}
.p2d i{display:block;height:100%}
.p2h2{display:flex;justify-content:space-between;font-size:12px;color:var(--text2);margin-top:3px}
.p2o{list-style:none;margin:0;padding:0;font-size:13px}
.p2o li{display:flex;gap:8px;align-items:center;min-height:24px}
.p2o .k{margin-left:auto;font-size:12px;color:var(--text2);white-space:nowrap}
.upd{height:20px;padding:0 8px;margin-right:8px;border:1px solid var(--accent);border-radius:4px;background:transparent;color:var(--accent);font:12px "Segoe UI Variable Text","Segoe UI",sans-serif;white-space:nowrap;flex:none}
.qm{background:var(--panel);padding:6px;font-size:13px;color:var(--text)}
.qr{display:flex;align-items:center;gap:8px;height:24px;padding:0 6px;margin-bottom:2px;border-radius:4px;white-space:nowrap}
.qr .k{margin-left:auto;font-size:12px;color:var(--text2)}
.qr.up>span:first-child{color:var(--accent)}
.qr.new{background:color-mix(in srgb,var(--accent) 16%,transparent)}
.ql{height:1px;background:var(--border);margin:4px 0}
.p2o .t{flex:none;min-width:46px;text-align:right;font-size:12px;white-space:nowrap;font-variant-numeric:tabular-nums}
.p2o .a{color:var(--accent);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0}
.p2o .d{color:var(--text2)}
.kp{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));border-bottom:1px solid var(--border)}
.kp>div{padding:14px 20px 14px;border-left:1px solid var(--border)}
.kp>div:first-child{border-left:0}
.kp .v{font-size:24px;line-height:30px;font-weight:600;font-variant-numeric:tabular-nums}
.kp .n{font-size:12px;color:var(--text2);line-height:17px}
.p2wide{padding:0 20px}
.p2wide .p2d{height:28px}
.p2g.three{grid-template-columns:repeat(3,minmax(0,1fr));column-gap:28px;border-top:1px solid var(--border)}
.p2ask{padding:14px 20px;display:flex;gap:10px;align-items:center;font-size:14px;border-bottom:1px solid var(--border);background:color-mix(in srgb,var(--warn) 9%,transparent)}
.p2ask .k{margin-left:auto;font-size:13px;color:var(--text2);white-space:nowrap}
.p2w{display:grid;grid-template-columns:minmax(0,1fr) 270px;flex:1}
.p2w>div{padding:4px 24px 20px}
.p2w>div:last-child{border-left:1px solid var(--border);padding:4px 20px 20px;background:var(--panel)}
.p2w .p2l{row-gap:3px}
.p2w .big{font-size:18px;line-height:26px;margin:0 0 12px;color:var(--text)}
.p2w .p2o{font-size:14px}
.p2w .p2o li{min-height:30px}
.p2w>div:last-child .p2r>span:first-child{width:86px}
.wk{display:grid;grid-template-columns:44px minmax(0,1fr) 74px;gap:7px 10px;align-items:center;font-size:12px;color:var(--text2)}
.wk .p2d{height:12px}
.wk .v{text-align:right;color:var(--text);font-variant-numeric:tabular-nums}
.p2g.two{border-top:1px solid var(--border)}
.p2w.one{grid-template-columns:minmax(0,1fr)}
.p2w.one>div:last-child{border-left:0;border-top:1px solid var(--border);padding:4px 24px 20px}
.p2w.t{grid-template-columns:minmax(0,1fr) 320px}
.sbtn{height:26px;padding:0 12px;border-radius:4px;display:inline-flex;align-items:center;font-size:13px;border:1px solid var(--border);background:var(--raised);color:var(--text)}
"""


def svg(body, size=14, box=14):
    return (f'<svg class="mk" width="{size}" height="{size}" viewBox="0 0 {box} {box}" '
            f'aria-hidden="true">{body}</svg>')


ASK = svg('<path d="M7 1.5a5.3 5 0 1 1-2.6 9.4L1.6 12.4l.9-2.9A5 5 0 0 1 7 1.5z" fill="var(--warn)"/>'
          '<text x="7" y="9.6" text-anchor="middle" font-size="7.5" font-weight="700" fill="var(--win)">?</text>')
WORK = svg('<circle cx="7" cy="7" r="5" fill="none" stroke="var(--info)" stroke-opacity=".3" stroke-width="2"/>'
           '<path d="M7 2a5 5 0 0 1 5 5" fill="none" stroke="var(--info)" stroke-width="2" stroke-linecap="round"/>')
DONE = svg('<circle cx="7" cy="7" r="6" fill="var(--ok)"/>'
           '<path d="M4 7.2l2 2 4-4.4" fill="none" stroke="var(--win)" stroke-width="1.7"/>')
IDLE = svg('<circle cx="7" cy="7" r="4.6" fill="none" stroke="var(--dis)" stroke-width="1.6"/>')
FOLD = ('<svg width="12" height="12" viewBox="0 0 10 10" style="flex:none" aria-hidden="true">'
        '<path d="M2 3.5l3 3 3-3" fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg>')


def icon(title, path, act=False):
    colour = "var(--accent)" if act else "var(--text2)"
    return (f'<button type="button" class="hb{" act" if act else ""}" title="{title}">'
            f'<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">'
            f'<path d="{path}" fill="none" stroke="{colour}" stroke-width="1.2"/></svg></button>')


GEAR = "M6 4.2a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 0 0 0-3.6zM6 1v1.6M6 9.4V11M1 6h1.6M9.4 6H11M2.5 2.5l1.1 1.1M8.4 8.4l1.1 1.1M9.5 2.5 8.4 3.6M3.6 8.4 2.5 9.5"
PIN = "M4 1h4l-.6 3.5L9.5 6.5H2.5L4.6 4.5zM6 6.5V11"
MINI = "M7.5 2v8M4.5 4 2.5 6l2 2"
PANE = "M1.5 2h9v8h-9zM5 2v8"
MIN = "M2 6.5h8"
MAX = "M2 2h8v8H2z"
BACK = "M2 4h6v6H2zM4 4V2h6v6H8"
CLOSE = "M2.5 2.5l7 7M9.5 2.5l-7 7"


UPD = "M6 1.5v5.5M3.5 4.8 6 7.3l2.5-2.5M2 10h8"


def update(words):
    """The button of a newer version: all words, one word, or an arrow."""
    if not words:
        return icon("Update to 0.6.0 (Ctrl+U)", UPD, True)
    return f'<button type="button" class="upd" title="Update to 0.6.0 (Ctrl+U)">{words}</button>'


def quick(app, new=False, missing=False):
    """The quick settings menu, in the Fleet app or in WinCraft."""
    def one(words, on, cls=""):
        tick = '<path d="M3 7.2l2.6 2.6L11 4.4" fill="none" stroke="var(--win)" stroke-width="1.7"/>' if on else ""
        box = 'fill="var(--accent)"' if on else 'fill="none" stroke="var(--text2)"'
        mark = f'<rect x="1" y="1" width="12" height="12" rx="3" {box}/>{tick}'
        return f'<div class="qr{cls}">{svg(mark)}<span>{words}</span></div>'

    line = '<div class="ql"></div>'
    rows = ('<div class="qr up"><span>Update to 0.6.0</span><span class="k">Ctrl+U</span></div>' + line) if new else ""
    fleet = "" if app else f'<div class="qr new"><span>{"Install" if missing else "Open"} the Fleet app</span></div>' + line
    rows += (one("Fade when the mouse is away", True) + one("Only open windows", True) + one("Stay on top", False)
             + (one("Show in the taskbar and Alt+Tab", True, " new") if app
                else one("Live in the tray (no taskbar button)", True, " new"))
             + one("Mini mode", False) + one("Fold chats idle for over 2 days", True)
             + one("Show a count on the tray icon", True) + line
             + '<div class="qr"><span>View</span><span class="k">&#8250;</span></div>' + line + fleet
             + '<div class="qr"><span>All settings…</span></div>')
    return f'<div class="qm">{rows}</div>'


FLEET_ICON = ('<svg width="16" height="16" viewBox="0 0 64 64" style="flex:none"><rect width="64" height="64" rx="14" fill="#1d2733"/>'
              '<circle cx="16" cy="17" r="5" fill="#8fb4d9"/><rect x="26" y="13" width="27" height="8" rx="4" fill="#8fb4d9"/>'
              '<circle cx="16" cy="32" r="7" fill="#e8a94f"/><rect x="26" y="27" width="30" height="10" rx="5" fill="#e8a94f"/>'
              '<circle cx="16" cy="47" r="5" fill="#8fb4d9"/><rect x="26" y="43" width="20" height="8" rx="4" fill="#8fb4d9"/></svg>')
TILE = ('<rect width="64" height="64" rx="14" fill="#1c1b19"/>'
        '<rect x="4" y="4" width="56" height="56" rx="11" fill="none" stroke="#b98a35" stroke-width="{line}"/>')
WIN_ICON = ('<svg width="16" height="16" viewBox="0 0 64 64" style="flex:none">' + TILE.format(line=3)
            + '<path d="M13 18l9 29 10-24 10 24 9-29" fill="none" stroke="#f3f3f3" stroke-width="7"/></svg>')
WIN_CHATS_ICON = ('<svg width="{0}" height="{0}" viewBox="0 0 64 64" style="flex:none">' + TILE.format(line=4)
                  + '<circle cx="18" cy="20" r="4" fill="#f3f3f3"/><rect x="27" y="16" width="23" height="8" rx="4" fill="#f3f3f3"/>'
                  '<circle cx="18" cy="33" r="6" fill="#e8a94f"/><rect x="27" y="28" width="25" height="10" rx="5" fill="#e8a94f"/>'
                  '<circle cx="18" cy="46" r="4" fill="#f3f3f3"/><rect x="27" y="42" width="17" height="8" rx="4" fill="#f3f3f3"/></svg>')


def brand(app, words):
    """The app's icon and name at the start of the header; the icon alone when there is no room."""
    name = "Fleet" if app else "WinCraft Chats"
    word = f'<b style="font-size:12px;font-weight:600;white-space:nowrap">{name}</b>' if words else ""
    return (f'<span title="{name}" style="display:inline-flex;align-items:center;gap:6px;margin-right:4px">'
            f'{FLEET_ICON if app else WIN_ICON}{word}</span>')


def header(maxed, pane, new="", app=True, words=False):
    counts = f'<span class="cnt">{ASK}1</span><span class="cnt">{WORK}2</span><span class="cnt">{DONE}1</span>'
    return ('<div class="hdr">' + brand(app, words) + counts + '<span class="sp"></span>' + new
            + icon("Quick settings (Ctrl+,)", GEAR) + icon("Stay on top", PIN)
            + icon("Mini mode (Ctrl+M)", MINI)
            + icon(("Hide" if pane else "Show") + " the right part (Ctrl+E)", PANE, pane)
            + icon("Minimize", MIN)
            + (icon("Restore", BACK) if maxed else icon("Maximize", MAX))
            + icon("Close", CLOSE) + "</div>")


TABS = ('<div class="tabs"><span class="tab on">Chats</span>'
        '<span class="tab" style="white-space:nowrap">Waits for you<span class="wtn">1</span></span>'
        '<span class="tab">Tasks</span><span class="tab">News</span><span class="tab">Stats</span></div>')


def row(mark, name, tag, time, text, picked=False, branch=False):
    """A chat row. The git branch is off since Fleet 0.11.0; `branch` shows it."""
    tag = f'<span class="tag">{tag}</span>' if branch else ""
    return (f'<div class="row two{" selrow" if picked else ""}"><span style="width:10px;flex:none"></span>{mark}'
            f'<div class="body"><div class="l1"><span class="nm">{name}</span>{tag}'
            f'<span class="tm">{time}</span></div><div class="t2">{text}</div></div></div>')


def group(name, count, line=False):
    return f'<div class="gh2{" ln" if line else ""}">{FOLD}<span>{name}</span><span class="gc">{count}</span></div>'


def listing(short=False):
    rows = [group("WinCraft", 3),
            row(ASK, "Fleet app", "main", "4 min", "Fleet 0.2.1 is ready. May I publish it?", True),
            row(WORK, "WinCraft design", "design/two-part", "2 min", "Editing the design page"),
            row(DONE, "Release notes", "main", "26 min", "The notes for 0.28.0 are written.")]
    if not short:
        rows += [group("F1OS", 3, True),
                 row(WORK, "Catalog import", "feeds", "11 min", "Running the tests"),
                 row(IDLE, "Order inbox", "main", "3 h", "The reply rules are in place."),
                 row(IDLE, "Site theme", "theme", "5 h", "Three screens left to check."),
                 group("Verdict AI", 2, True),
                 row(IDLE, "Search page", "main", "8 h", "Search answers in 0.4 s now."),
                 row(IDLE, "Court data", "data", "1 d", "The new month is loaded.")]
    return '<div class="list">' + "".join(rows) + "</div>"


def long_listing():
    more = [group("WinCraft site", 2, True),
            row(DONE, "Fleet page", "main", "1 h", "The page shows version 0.2.1."),
            row(IDLE, "Screenshots", "main", "6 h", "Nine pictures are ready."),
            group("AutoQuest", 3, True),
            row(WORK, "Bounty rules", "rules", "7 min", "Reading the task lists"),
            row(IDLE, "Daily judge", "main", "9 h", "Yesterday is judged."),
            row(IDLE, "World map", "map", "1 d", "Two maps to choose from."),
            group("BetterForm", 2, True),
            row(IDLE, "Training log", "main", "1 d", "The import can be undone now."),
            row(IDLE, "Coach view", "coach", "1 d", "The first screen is drawn."),
            group("Home servers", 3, True),
            row(IDLE, "Backups", "main", "14 h", "Last night's copy is fine."),
            row(IDLE, "Alerts", "main", "1 d", "The test alert arrived."),
            row(IDLE, "Power plan", "main", "2 d", "Waits for the new battery."),
            group("Svitlo", 2, True),
            row(IDLE, "Outage bot", "main", "1 d", "The new source answers."),
            row(IDLE, "Backup source", "kyiv", "2 d", "Checked against the site.")]
    return listing()[:-6] + "".join(more) + "</div>"


def now(first=True, ring=True):
    return (f'<div class="p2s{" f" if first else ""}"><b>Now</b>'
            '<p class="p2q">Fleet 0.2.1 is ready: all tests pass and the checksum is written. May I publish it?</p>'
            '<div class="p2r"><span>Status</span><span>asks you, for 4 min</span></div>'
            '<div class="p2r"><span>Project</span><span>wincraft · main</span></div>'
            '<div class="p2r"><span>Agent</span><span>Claude Code · Opus 5.6</span></div>'
            '<div class="p2r"><span>Started</span><span>12 Nov, 41 days ago</span></div></div>')


CONTEXT = ('<div class="p2s"><b>Context</b><div class="p2bar"><i style="width:64%;background:var(--accent)"></i></div>'
           '<div class="p2n" style="font-size:13px;color:var(--text)">318k of 500k (64%)</div>'
           '<div class="p2n" style="margin-top:2px">182k left before it compacts · compacted 2 times</div></div>')

OK = '<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true" style="flex:none"><path d="M3 7.4l2.6 2.6L11 4.4" fill="none" stroke="var(--ok)" stroke-width="1.7"/></svg>'
CUR = '<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true" style="flex:none"><circle cx="7" cy="7" r="4" fill="var(--info)"/></svg>'
OPEN = '<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true" style="flex:none"><circle cx="7" cy="7" r="4" fill="none" stroke="var(--text2)" stroke-width="1.3"/></svg>'

PLAN = ('<div class="p2s"><b>The session works on · 3 of 5 done</b><ul class="p2o">'
        f'<li class="d">{OK}Build the taskbar button</li><li class="d">{OK}Test it on a clean Windows</li>'
        f'<li class="d">{OK}Write the notes</li><li>{CUR}Publish Fleet 0.2.1<span class="k">now</span></li>'
        f'<li>{OPEN}Check the update from 0.2.0</li></ul></div>')

def mine(tasks, more):
    """The user's tasks: (title, kind or reason, minutes or None, ready)."""
    ready = [t for t in tasks if t[3]]
    wait = [t for t in tasks if not t[3]]
    total = lambda ts: sum(t[2] or 0 for t in ts)
    rows = "".join(
        f'<li{"" if r else ' class="d"'}>{CUR if r else OPEN}<span class="a"{"" if r else ' style="color:var(--text2)"'}>{t}</span>'
        f'<span class="k">{k}</span><span class="t">{f"{m} min" if m else "–"}</span></li>' for t, k, m, r in tasks)
    none = sum(t[2] is None for t in tasks)
    note = f' · {none} without a time' if none else ""
    return (f'<div class="p2s"><b>Your tasks in WinCraft · {len(tasks)} tasks, about {total(tasks)} min</b>'
            f'<div class="p2n" style="margin:-4px 0 6px">{len(ready)} ready, about {total(ready)} min · {len(wait)} waiting, about {total(wait)} min{note}</div>'
            f'<ul class="p2o">{rows}</ul>'
            + ('<div class="p2n"><span style="color:var(--accent)">Show all on the Tasks tab</span></div>' if more else "") + "</div>")


MINE = mine([("109. Try the Fleet app next to WinCraft", "test", 3, True), ("113. See Fleet in the taskbar and in Alt+Tab", "test", 2, True),
             ("103. See that the old name still finds Fleet", "test", 1, True), ("106. Apply again for free signing", "until 15 Feb", 10, False)], True)


PLAN_LONG = ('<div class="p2s"><b>The session works on · 5 of 9 done</b><ul class="p2o">'
             + "".join(f'<li class="d">{OK}{t}</li>' for t in (
                 "Read how the window is made", "Build the taskbar button", "Add the switch to Settings",
                 "Test it on a clean Windows", "Write the notes"))
             + f'<li>{CUR}Publish Fleet 0.2.1<span class="k">now</span></li>'
             + "".join(f'<li>{OPEN}{t}</li>' for t in (
                 "Check the update from 0.2.0", "Update the page", "Tell the design session")) + "</ul></div>")

MINE_LONG = mine([(t, "test", m, True) for t, m in (
    ("101. See that a Fleet card closed with × stays closed", 3), ("103. See that the old name still finds Fleet", 1),
    ("107. Try real terminal sessions and a Codex approval", 15), ("109. Try the Fleet app next to WinCraft", 3),
    ("111. Open Fleet once on a PC without WinCraft", None), ("113. See Fleet in the taskbar and in Alt+Tab", 2))]
    + [("100. Clear the red Chrome icons with Ctrl+M", "next red icon", 5, False), ("106. Apply again for free signing", "until 15 Feb", 10, False)], False)


def week(first=False):
    """One line a day, 08:00 to 24:00: worked, waited for you, idle."""
    days = [("Wed", "2 h 05", [("", 60), ("w", 50), ("y", 8), ("w", 75), ("", 767)]),
            ("Thu", "3 h 10", [("", 20), ("w", 90), ("y", 30), ("", 200), ("w", 100), ("", 520)]),
            ("Fri", "4 h 40", [("w", 120), ("y", 12), ("w", 60), ("", 150), ("w", 100), ("y", 40), ("", 478)]),
            ("Sat", "2 h 30", [("", 240), ("w", 150), ("y", 15), ("", 555)]),
            ("Sun", "5 h 15", [("", 90), ("w", 165), ("y", 25), ("w", 150), ("", 530)]),
            ("Mon", "5 h 00", [("w", 110), ("y", 14), ("w", 130), ("", 120), ("y", 35), ("w", 60), ("", 491)]),
            ("Today", "4 h 10", [("w", 70), ("y", 10), ("w", 60), ("y", 21), ("", 100), ("w", 75), ("y", 20),
                                 ("w", 45), ("", 55), ("y", 4), ("", 500)])]
    colour = {"w": "var(--info)", "y": "var(--warn)", "": "transparent"}
    out = ""
    for name, worked, parts in days:
        assert sum(n for _, n in parts) == 960, name
        assert sum(n for k, n in parts if k == "w") == int(worked[0]) * 60 + int(worked[-2:]), name
        bar = "".join(f'<i style="width:{n / 9.6:.2f}%;background:{colour[k]}"></i>' for k, n in parts)
        out += f'<span>{name}</span><div class="p2d">{bar}</div><span class="v">{worked} min</span>'
    return (f'<div class="p2s{" f" if first else ""}"><b>Worked in 7 days · 26 h 50 min</b><div class="wk">{out}'
            '<span></span><div class="p2h2" style="margin:0"><span>08:00</span><span>16:00</span><span>24:00</span></div><span></span></div></div>')


def tokens(first=True):
    days = [22, 31, 44, 28, 51, 50.8, 41.2]
    cols = "".join(f'<i style="height:{round(d / 51 * 100)}%" title="{d}M tokens"></i>' for d in days)
    names = "".join(f"<span>{n}</span>" for n in ("Wed", "Thu", "Fri", "Sat", "Sun", "Mon", "Today"))
    return (f'<div class="p2s{" f" if first else ""}"><b>Tokens and cost</b><table class="p2t">'
            '<tr><th></th><th>Today</th><th>7 days</th><th>All time</th></tr>'
            '<tr><td>Tokens</td><td>41.2M</td><td>268M</td><td>1.24B</td></tr>'
            '<tr><td>Cost at API prices</td><td>about $38</td><td>about $241</td><td>about $1,080</td></tr></table>'
            f'<div class="p2c">{cols}</div><div class="p2x">{names}</div>'
            '<div class="p2bar" style="margin-top:14px"><i style="width:82%;background:var(--accent)"></i>'
            '<i style="width:14%;background:var(--ok)"></i><i style="width:4%;background:var(--warn)"></i></div>'
            '<div class="p2l"><span><i style="background:var(--accent)"></i>Opus 82%</span>'
            '<span><i style="background:var(--ok)"></i>Sonnet 14%</span>'
            '<span><i style="background:var(--warn)"></i>Haiku 4%</span><span>Subagents 23%</span></div>'
            '<div class="p2n">The cost is an estimate. A Claude subscription does not charge it.</div></div>')


def activity():
    parts = [("w", 70), ("y", 10), ("w", 60), ("y", 21), ("", 100), ("w", 75), ("y", 20), ("w", 45), ("", 55), ("y", 4)]
    total = sum(n for _, n in parts)
    colour = {"w": "var(--info)", "y": "var(--warn)", "": "transparent"}
    bar = "".join(f'<i style="width:{n / total * 100:.2f}%;background:{colour[k]}"></i>' for k, n in parts)
    return (f'<div class="p2s"><b>Activity today</b><div class="p2d">{bar}</div>'
            '<div class="p2h2"><span>08:00</span><span>15:40</span></div>'
            '<div class="p2l"><span><i style="background:var(--info)"></i>Worked 4 h 10 min</span>'
            '<span><i style="background:var(--warn)"></i>Waited for you 55 min</span>'
            '<span><i style="background:color-mix(in srgb,var(--text2) 30%,transparent)"></i>Idle 2 h 35 min</span></div>'
            '<div class="p2r" style="margin-top:10px"><span style="width:150px">Your usual answer</span><span>after 20 min</span></div>'
            '<div class="p2r"><span style="width:150px">Your messages</span><span>14 today · 96 in 7 days</span></div></div>')


def right(two=True, head=""):
    if two:
        body = (f'<div class="p2g"><div>{now()}{CONTEXT}{PLAN}{MINE}</div><div>{tokens()}{activity()}</div></div>')
    else:
        body = f'<div class="p2g one"><div>{now()}{CONTEXT}{PLAN}{MINE}{tokens(False)}{activity()}</div></div>'
    return (f'<div class="p2h">{ASK}<span class="t">Fleet app</span>'
            '<span class="p2b"><span class="nbtn">Open the chat<span class="p2k">Enter</span></span></span></div>'
            '<div class="tabs" style="padding:0 14px"><span class="tab on">Stats</span></div>' + body)


TALL = (1463, 1598)  # the creator's vertical monitor: 2560 x 2880 at 175%


def option_a():
    return (f'<div class="p2h">{ASK}<span class="t">Fleet app</span>'
            '<span class="p2b"><span class="nbtn">Open the chat<span class="p2k">Enter</span></span></span></div>'
            '<div class="tabs" style="padding:0 14px"><span class="tab on">Stats</span></div>'
            f'<div class="p2g"><div>{now()}{CONTEXT}{PLAN_LONG}{MINE_LONG}</div><div>{tokens()}{activity()}{week()}</div></div>')


def head2():
    return (f'<div class="p2h">{ASK}<span class="t">Fleet app</span><span class="s">wincraft · main · Opus 5.6</span>'
            '<span class="p2b"><span class="nbtn">Open the chat<span class="p2k">Enter</span></span></span></div>'
            '<div class="tabs" style="padding:0 14px"><span class="tab on">Stats</span></div>')


def option_b():
    """Numbers first: four big values, the day across the whole width, then three columns."""
    def value(v, n, extra=""):
        return f'<div><div class="n">{n}</div><div class="v">{v}</div>{extra}</div>'
    kpis = ('<div class="kp">'
            + value("64%", "Context", '<div class="n">182k left before it compacts</div>')
            + value("41.2M", "Tokens today", '<div class="n">268M in 7 days</div>')
            + value("about $38", "Cost today, API prices", '<div class="n">about $241 in 7 days</div>')
            + value("55 min", "Waited for you today", '<div class="n">you usually answer after 20 min</div>')
            + "</div>")
    ask = (f'<div class="p2ask">{ASK}<span>Fleet 0.2.1 is ready: all tests pass and the checksum is written. '
           'May I publish it?</span><span class="k">4 min</span></div>')
    day = activity().split('<div class="p2r" style="margin-top:10px">')[0].replace('class="p2s"', 'class="p2s f"') + "</div>"
    tok = tokens().replace("<b>Tokens and cost</b>", "<b>Tokens, 7 days</b>")
    tok = re.sub(r'<table class="p2t">.*?</table>', "", tok)
    first = lambda x: x.replace('class="p2s"', 'class="p2s f"')
    return (head2() + ask + kpis + f'<div class="p2wide">{day}</div>'
            f'<div class="p2wide">{week()}</div>'
            f'<div class="p2g two"><div>{first(PLAN_LONG)}</div><div>{first(MINE_LONG)}</div></div>'
            f'<div class="p2wide">{tok.replace("p2s f", "p2s")}</div>')


COPY = ('<svg width="12" height="12" viewBox="0 0 12 12" style="flex:none" aria-hidden="true">'
        '<path d="M4 4h6v6.5H4zM2 8V1.5h6" fill="none" stroke="currentColor" stroke-width="1"/></svg>')
BRANCH = ('<svg width="14" height="14" viewBox="0 0 24 24" style="flex:none" aria-hidden="true">'
          '<path d="M6.5 7.7v8.6M17.5 7.7v1.8q0 3-3 3h-8" fill="none" stroke="currentColor" stroke-width="2"/>'
          '<g fill="none" stroke="currentColor" stroke-width="2"><circle cx="6.5" cy="5" r="2.7"/><circle cx="6.5" cy="19" r="2.7"/><circle cx="17.5" cy="5" r="2.7"/></g></svg>')


def branch_line(words="main", mark=COPY, style=""):
    """The branch and the model under the state (Fleet 0.11.0, the symbol since 0.11.1); a click copies the branch."""
    return ('<div style="display:flex;align-items:center;height:20px;font-size:13px;color:var(--text2);margin:2px 0 6px">'
            f'<span style="display:inline-flex;align-items:center;gap:5px;border-radius:4px;{style}">{BRANCH}{words}{mark}</span>'
            '<span style="white-space:pre"> · Opus 5.6</span></div>')


def option_c(one=False):
    """Work first: the question, the plan and your tasks in large text; all numbers in a slim side column."""
    first = lambda x: x.replace('class="p2s"', 'class="p2s f"')
    main = ('<div class="p2s f"><b style="color:var(--warn)">Asks you · 4 min</b>' + branch_line() +
                        '<p class="big">Fleet 0.2.1 is ready: all tests pass and the checksum is written. May I publish it?</p>'
            '<span class="nbtn">Open the chat<span class="p2k">Enter</span></span></div>' + (PLAN + MINE if one else PLAN_LONG + MINE_LONG))
    facts = ('<div class="p2s"><b>Tokens</b>'
             '<div class="p2r"><span>Today</span><span>41.2M · about $38</span></div>'
             '<div class="p2r"><span>7 days</span><span>268M · about $241</span></div>'
             '<div class="p2r"><span>All time</span><span>1.24B · about $1,080</span></div>'
             '<div class="p2bar" style="margin-top:10px"><i style="width:82%;background:var(--accent)"></i>'
             '<i style="width:14%;background:var(--ok)"></i><i style="width:4%;background:var(--warn)"></i></div>'
             '<div class="p2l" style="gap:4px 12px"><span><i style="background:var(--accent)"></i>Opus 82%</span>'
             '<span><i style="background:var(--ok)"></i>Sonnet 14%</span>'
             '<span><i style="background:var(--warn)"></i>Haiku 4%</span><span>Subagents 23%</span></div>'
             '<div class="p2n">Cost at API prices, an estimate.</div></div>')
    about = ('<div class="p2s"><b>About</b><div class="p2r"><span>Project</span><span>wincraft</span></div>'
             '<div class="p2r"><span>Branch</span><span>main</span></div>'
             '<div class="p2r"><span>Agent</span><span>Claude Code · Opus 5.6</span></div>'
             '<div class="p2r"><span>Started</span><span>12 Nov</span></div>'
             '<div class="p2r"><span>Messages</span><span>14 today</span></div></div>')
    act = activity().split('<div class="p2r" style="margin-top:10px">')[0] + ('<div class="p2r" style="margin-top:8px">'
          '<span>You answer</span><span>after 20 min, usually</span></div></div>')
    top = (f'<div class="p2h">{ASK}<span class="t">Fleet app</span></div>'
           '<div class="tabs" style="padding:0 14px"><span class="tab on">Stats</span></div>')
    return top + f'<div class="p2w {"one" if one else "t"}"><div>{main}</div><div>{first(CONTEXT)}{facts}{act}{"" if one else week()}{about}</div></div>'


def window(theme, width, height, body, maxed=False, pane=True, short=False, corner=8, tall=False):
    left = f'<div class="lp"{"" if body else " style=width:100%"}>{TABS}{long_listing() if tall else listing(short)}</div>'
    rest = f'<div class="split"></div><div class="rp">{body}</div>' if body else ""
    return (f'<div class="{theme} deck w2" style="width:{width}px;min-height:{height}px;border-radius:{corner}px">'
            f'{header(maxed, pane, words=True)}<div class="parts">{left}{rest}</div></div>')


def big(theme, header_html, name, wide=360):
    return (f'<div><div class="cap">{name}</div><div class="{theme} deck" style="width:{wide}px">{header_html}</div></div>')


EMPTY = ('<div style="flex:1;display:flex;align-items:center;justify-content:center;padding:60px;text-align:center;'
         'color:var(--text2);font-size:13px;line-height:20px">Pick a chat at the left<br>to see its stats here.</div>')
COUNTING = ('<div class="p2g one"><div><div class="p2s f"><b>Tokens and cost</b><table class="p2t">'
            '<tr><th></th><th>Today</th><th>7 days</th><th>All time</th></tr>'
            '<tr><td>Tokens</td><td>2.1M</td><td>9.4M</td><td style="color:var(--text2)">counting…</td></tr>'
            '<tr><td>Cost at API prices</td><td>about $2</td><td>about $8</td><td style="color:var(--text2)">counting…</td></tr></table></div>'
            '<div class="p2s"><b>Activity today</b><div class="p2n" style="margin:0">Fleet reads this chat for the first time. '
            'The rest of the page is ready.</div></div></div></div>')
NOPLAN = ('<div class="p2g one"><div><div class="p2s f"><b>The session works on</b><div class="p2n" style="margin:0">This session has no plan right now.</div></div>'
          '<div class="p2s"><b>Your tasks in F1OS</b><div class="p2n" style="margin:0">Nothing waits for you in this project.</div></div>'
          '<div class="p2s"><b>Tokens and cost</b><div class="p2n" style="margin:0">Not known for this chat.</div></div></div></div>')


def panel(name, body):
    return (f'<div><div class="cap">{name}</div><div class="dark deck" style="width:360px;min-height:210px;display:flex;'
            f'flex-direction:column">{body}</div></div>')


SECTION = (
    '<section data-part="twopart"><h2>27. The two-part window and a session\'s Stats page (decided 2026-12-22: Option C)</h2>'
    '<p>Asked on 2026-12-22: a maximize button, today\'s list as the left part, and a new right part that shows the stats '
    'of the picked session. Decided in a Q&amp;A: the right part follows the picked row, not the mouse; it shows when the window '
    'is wide, and a button hides it; one click opens a chat and shows it; more pages come later. Fleet mostly stands on a vertical monitor, so options A to C are drawn at that size: '
    '1463 by 1598 px (2560 by 2880 at 175%). On a wide monitor the same page is shorter and scrolls.</p>'
    '<h3 style="margin-top:26px">27a. Option A, balanced (not chosen)</h3>'
    '<p>The left part is the list you know, 360 px wide; drag the line between the parts to change it. '
    'The right part has the chat\'s name, a row of pages (today only Stats) and the page. '
    'Two columns: what is going on at the left, the numbers at the right. The week shows only when there is room for it.</p>'
    + window("dark", *TALL, option_a(), maxed=True, corner=0, tall=True)
    + '<h3 style="margin-top:34px">27b. Option B, numbers first (not chosen)</h3>'
    '<p>Four big numbers that you read in one look, then the day across the whole width. The question has its own line at the top. '
    'The week, the plan, your tasks and the tokens follow below.</p>'
    + window("dark", *TALL, option_b(), maxed=True, corner=0, tall=True)
    + '<h3 style="margin-top:34px">27c. Option C, work first <span class="rec">your pick</span></h3>'
    '<p>The question, the plan and your tasks get the room and larger text. All numbers are in one slim column at the far right, '
    'which stays in place when more pages come.</p>'
    + window("dark", *TALL, option_c(), maxed=True, corner=0, tall=True)
    + '<h3 style="margin-top:34px">27d. Option C in half a screen, light: one column</h3>'
    '<p>Under 720 px for the right part, the slim column goes under the rest and the page scrolls. The order stays: the question, the plan, your tasks, then the numbers.</p>'
    + window("light", 800, 700, option_c(True))
    + '<h3 style="margin-top:34px">27e. The header buttons</h3>'
    '<p>Two new buttons: the right part (Ctrl+E) before Minimize, and Maximize between Minimize and Close. '
    'A double-click on the empty header maximizes too.</p><div class="side">'
    + big("dark", header(False, False), "Narrow: the list alone, as today")
    + big("dark", header(False, True), "The right part is on")
    + big("dark", header(True, True), "Maximized: the button says Restore")
    + '</div><p style="margin-top:16px">Only while a newer Fleet is known, a button stands left of the gear. One click or Ctrl+U updates, and Fleet opens again at the same place. '
    'The first row of the Ctrl+, menu says the same. In WinCraft\'s palette, "Update Fleet" does it too.</p><div class="side">'
    + big("dark", header(False, False, update("Update to 0.6.0")), "A newer version is known", 440)
    + big("dark", header(False, False, update("Update")), "Less room")
    + big("dark", header(False, False, update("")), "No room: an arrow")
    + '</div><p style="margin-top:16px">The quick settings menu (Ctrl+,). Right under "Stay on top" is the switch for the taskbar and Alt+Tab. '
    'It works at once and the window stays where it is. WinCraft Chats, the list inside WinCraft, has "Live in the tray" at that place.</p><div class="side">'
    + big("dark", quick(True), "The Fleet app", 300)
    + big("dark", quick(True, True), "The Fleet app, a newer version is known", 300)
    + big("light", quick(False), "WinCraft Chats", 300)
    + '</div><h3 style="margin-top:34px">27f. When something is missing</h3><div class="side">'
    + panel("No chat is picked", EMPTY) + panel("A big chat, read for the first time", COUNTING)
    + panel("No plan, no tasks, or an agent with no numbers", NOPLAN)
    + '</div><h3 style="margin-top:34px">27g. How it behaves</h3><ul>'
    '<li><b>When it shows:</b> from 800 px width on. Hide it with the button or Ctrl+E; Fleet remembers that. '
    'In a narrow window the same button makes the window 800 px wide, and hiding brings the old width back.</li>'
    '<li><b>Mouse:</b> one click opens a chat, everywhere, and shows it at the right too. Ctrl and a click show it without opening. The setting "Open a chat with" offers "Double-click" in place of "One click".</li>'
    '<li><b>Keyboard:</b> the arrow keys change the chat at the right. Enter opens it. F6 goes to the other part. Esc comes back to the list.</li>'
    '<li><b>The other tabs:</b> on Tasks, News and Stats the right part keeps the chat that was picked last. '
    'The Stats tab at the left is about all chats; the Stats page at the right is about one.</li>'
    '<li><b>Speed:</b> status, context and tokens show at once. What must be read from the chat\'s file comes in after, '
    'and the page never waits for it. Fleet reads only what was added since the last time.</li>'
    '<li><b>Your tasks:</b> a click opens the project\'s task list at that task. Ready tasks first; all of them when there is room, else five and a line to the rest. Each task has its estimated time at the right, from the task list ("about 5 minutes"). The heading has the number of open tasks and their total time, and the line under it splits both into ready and waiting. A task without a time shows a dash, and the line says how many there are.</li>'
    '<li><b>A narrow list:</b> the tabs move closer together. When that is not enough, "Waits for you" becomes "Waits", then the count on News becomes a dot, then every count does.</li>'
    '<li><b>Mini mode</b> has no right part.</li></ul>'
    '<h3 style="margin-top:34px">27h. Which one am I using? (built in WinCraft 0.34.0 and Fleet 0.8.0) <span class="rec">your picks</span></h3>'
    '<p>Asked on 2026-12-22: "I must clearly see what I am using right now". The Fleet app and the list inside WinCraft run the same code and looked the same. '
    'Now "Fleet" is only the app. The list inside WinCraft is called "WinCraft Chats". The header starts with the icon and the name.</p><div class="side">'
    + big("dark", header(False, True, words=True), "The Fleet app", 560)
    + big("dark", header(False, True, app=False, words=True), "WinCraft Chats, the list inside WinCraft", 560)
    + '</div><div class="side" style="margin-top:16px">'
    + big("light", header(False, True, words=True), "The Fleet app, light", 560)
    + big("light", header(False, True, app=False, words=True), "WinCraft Chats, light", 560)
    + '</div><p style="margin-top:16px">In a narrow window the name goes first, and the icon stays. The counts and the update button keep their room. '
    'The counts stand closer together then, 4 px apart. The tooltip of the icon always says the name. In mini mode only the icon shows, above the "Full list" button, so the strip at the top is 44 px high.</p><div class="side">'
    + big("dark", header(False, False), "The Fleet app, narrow")
    + big("dark", header(False, False, app=False), "WinCraft Chats, narrow")
    + '</div><p style="margin-top:16px">The menu of WinCraft Chats has one more row above "All settings…". It opens the Fleet app, or installs it when its program is missing. '
    'Nothing starts or installs without the click.</p><div class="side">'
    + big("dark", quick(False), "The Fleet app is installed, but not running", 300)
    + big("dark", quick(False, missing=True), "The Fleet app is not installed", 300)
    + '<div><div class="cap">Next to the clock: Fleet, WinCraft, WinCraft Chats</div><div class="dark deck" style="width:300px;padding:18px;display:flex;gap:18px;align-items:center;box-sizing:border-box">'
    + FLEET_ICON.replace('width="16" height="16"', 'width="32" height="32"') + WIN_ICON.replace('width="16" height="16"', 'width="32" height="32"') + WIN_CHATS_ICON.format(32) + "</div>"
    '<p style="width:300px">WinCraft Chats gets its own icon next to the clock: the three rows on WinCraft\'s dark tile. '
    'So it is neither Fleet nor a second W.</p></div>'
    + '</div></section>')

if __name__ == "__main__":
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="twopart">.*?</section>', "", page, flags=re.S)
    page = re.sub(r"/\*twopart\*/.*?/\*end twopart\*/", "", page, flags=re.S)
    page = page.replace("</style>", "/*twopart*/" + CSS + "/*end twopart*/</style>", 1)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    page = page[:rules] + SECTION + page[rules:]
    PAGE.write_text(page, encoding="utf8", newline="\n")
