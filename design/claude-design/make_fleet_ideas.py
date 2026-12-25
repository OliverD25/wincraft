"""Writes sections 31 to 34 (drawn 2026-12-23, not built yet) into "Fleet.dc.html":
more rows in the left part, sub-sessions that are not in Fleet, the Roadmap page, the Notion link.

Run from the repo root, after make_fleet_projects.py and before make_fleet_nav.py:
python -I -X utf8 design/claude-design/make_fleet_ideas.py
Safe to run twice: it replaces its own sections. All names are invented."""
import base64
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
.lkn{width:500px;box-sizing:border-box;display:flex;align-items:center;gap:12px;padding:12px 14px;border-radius:8px;border:1px solid var(--border);background:var(--raised);line-height:20px}
.lkn>div{flex:1;min-width:0;display:flex;flex-direction:column}
.lkn small{font-size:12px;line-height:16px;color:var(--text2)}
.lkn b{font-size:14px;font-weight:400}
.lkn div>span{font-size:12px;line-height:18px;color:var(--text2)}
.lki{flex:none;width:28px;height:28px;border:1px solid var(--border);border-radius:6px;display:grid;place-items:center;color:var(--text2)}
.lkb{flex:none;border:1px solid var(--accent);color:var(--accent);border-radius:4px;padding:5px 12px;font-size:14px}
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
.rmt{list-style:none;padding:0;margin:8px 0 0;font-size:14px}.rmt li{min-height:26px;display:flex;gap:9px;align-items:center;color:var(--text)}
.rmt i{width:14px;height:14px;border:1px solid var(--text2);border-radius:3px;font-style:normal;font-size:12px;line-height:12px;text-align:center;flex:none}
.rmt .y{color:var(--text2)}.rmt .y i{border-color:var(--ok);color:var(--ok)}.rmt .yo{font-size:12px;color:var(--warn);margin-left:4px}
.rmp p{margin:0;font-size:13px;line-height:18px;color:var(--text2);max-width:none}
.rmg{display:flex;align-items:center;gap:18px;margin-top:14px;padding:16px 20px;border-radius:10px;background:linear-gradient(100deg,color-mix(in srgb,var(--accent) 20%,var(--win)),var(--raised) 70%)}
.rmg .d{flex:none;display:flex}.rmg .g{flex:1;min-width:0}.rmg .h{font-size:12px;font-weight:600;color:var(--accent)}.rmg .n{font-size:19px;font-weight:600;color:var(--text);margin:1px 0 3px}
.rmg .s{flex:none;text-align:center;font-size:12px;color:var(--text2);padding-left:18px;border-left:1px solid var(--border)}.rmg .s b{display:block;font-size:19px;color:var(--text)}
.rmk{display:flex;align-items:center;gap:5px;margin-top:16px;min-height:158px}
.rmc{position:relative;flex:1 1 0;min-width:0;border-radius:10px;padding:10px 12px;font-size:13px;line-height:17px;color:var(--text)}
.rmc .k{font-size:12px;color:var(--text2)}.rmc .n{font-weight:600}.rmc p{margin:4px 0 0;font-size:12px;line-height:16px}.rmc .f{font-size:12px;color:var(--text2);margin-top:7px}
.rmc.done{background:color-mix(in srgb,var(--ok) 13%,var(--win))}
.rmc.now{flex-grow:2;padding:18px 16px 16px;background:color-mix(in srgb,var(--accent) 22%,var(--win));box-shadow:0 0 0 2px var(--accent),0 6px 22px color-mix(in srgb,var(--accent) 26%,transparent)}
.rmc.now .n{font-size:16px;line-height:21px}.rmc.now p{font-size:13px;line-height:18px;color:var(--text)}.rmc.now .f{color:var(--text)}
.rmc.next{flex-grow:1.35;border:1px solid var(--text2)}.rmc.later{border:1px dashed var(--border)}.rmc.later .n{font-weight:400;color:var(--text2)}
.rmh{position:absolute;top:-10px;left:14px;height:20px;line-height:20px;padding:0 9px;border-radius:10px;background:var(--accent);color:var(--win);font-size:12px;font-weight:600;white-space:nowrap}
.rmp2{display:flex;gap:4px;margin-top:6px}.rmp2 i{flex:1;height:5px;border-radius:3px;background:color-mix(in srgb,var(--text2) 28%,transparent)}.rmp2 i.y{background:var(--ok)}.now .rmp2 i.y{background:var(--accent)}
.rmo{margin-top:16px;padding:14px 18px;border-radius:10px;background:var(--raised)}.rmo .h{font-size:15px;font-weight:600;color:var(--text)}.rmo .h span{font-size:12px;font-weight:400;color:var(--text2);margin-left:8px}
.rmw{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;margin-top:8px}
.rmq{border-top:3px solid var(--c);border-radius:4px;padding-top:8px}.rmq .h{font-size:13px;font-weight:600;color:var(--text);display:flex}.rmq .h i{display:none}.rmq .h span{margin-left:auto;color:var(--text2);font-weight:400}
.rmq .t{margin-top:8px;padding:8px 10px;border-radius:8px;background:var(--raised);font-size:13px;line-height:17px;color:var(--text)}.rmq .t b{color:var(--c);margin-right:6px}.rmq .t small{display:block;font-size:12px;color:var(--text2);margin-top:3px}
.rms{display:flex;align-items:center;gap:18px;margin-top:10px;padding:10px 20px 10px 17px;border-left:3px solid var(--info);border-radius:0 8px 8px 0;background:color-mix(in srgb,var(--info) 13%,var(--win))}
.rms .g{flex:1;min-width:0}.rms .h{font-size:12px;font-weight:600;color:var(--info);margin-right:8px}.rms .n{font-size:15px;font-weight:600;color:var(--text)}
.rms .o{color:var(--accent)}.rms .e{width:150px;flex:none;text-align:right;font-size:12px;color:var(--text2)}.rms .rmp2 i{height:6px}.rms .rmp2 i.y{background:var(--info)}
.rmn{display:flex;align-items:center;gap:18px;margin-top:14px;padding:16px 20px;border:1.5px dashed var(--accent);border-radius:10px}
.rmn .g{flex:1;min-width:0}.rmn .n{font-size:19px;font-weight:600;color:var(--text)}
.ixf{flex:none;vertical-align:-2px}
.tkn{position:absolute;left:-3px;bottom:0;height:14px;line-height:14px;padding:0 4px;border-radius:3px;background:var(--text);color:var(--win);font-size:12px;font-weight:600}
.tkr{display:flex;border-bottom:1px solid var(--border);background:var(--panel);padding:0 6px}.tkr .tab{position:relative;height:34px;padding:0 12px;white-space:nowrap}
.kyt td:first-child{white-space:nowrap}.kyt kbd{font:12px 'Segoe UI',system-ui,sans-serif;border:1px solid #6b6767;border-radius:4px;padding:1px 6px}
.bl{width:640px;padding:0 0 12px;font-size:13px}.bl .sh{display:flex;align-items:center;gap:8px;height:28px;padding:0 12px;margin-top:4px;border-top:1px solid var(--border)}
.bl .sh b,.bl .sr b{font-weight:600;color:var(--text)}.bl .e{margin-left:auto;font-size:12px;color:var(--text2);white-space:nowrap}
.bl h5{margin:0;height:22px;line-height:22px;padding:0 12px 0 36px;font-size:12px;font-weight:600;color:var(--text2)}
.bl .sr{display:flex;align-items:center;gap:8px;height:22px;padding:0 12px 0 48px;color:var(--text)}.bl .sr small{font-size:12px;color:var(--text2)}
.apc .bad,.bl .bad{color:var(--bad)}
.apc{width:560px;padding:16px 20px;font-size:15px}.apc pre{margin:8px 0;padding:10px 12px;border-radius:4px;background:var(--raised);font:14px Consolas,monospace;white-space:pre-wrap}
.apc .bs{display:flex;justify-content:flex-end;gap:8px;margin-top:12px;align-items:center}.apc .bs>span:first-child{margin-right:auto;font-size:14px;color:var(--text2)}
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


def viewmenu(theme):
    item = lambda text, on, key="", new=False: (f'<div class="mi{" kon" if new else ""}" style="{"" if new else "background:none"}"><span><span style="display:inline-block;width:20px;color:var(--accent)">{"✓" if on else ""}</span>{text}</span>'
                                                f'<span class="mk2">{key}</span></div>')
    return (f'<div class="{theme}" style="background:none"><div class="menu" style="width:400px">'
            + item("A line of text (the question, or what it does)", True) + item("One line for each chat", True, "Ctrl+L", True)
            + item("Time in the status", True) + item("Git branch", False) + item("Job count", True) + item("Model name", True)
            + item("Quick access numbers", True) + "</div></div>")


SPACE = (
    '<section data-part="idea-space"><h2>31. More rows in the left part (built, Fleet 0.13.0)</h2>'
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
    '<p>Left: this other way. Right: step 2, in light.</p>'
    '<h3 style="margin-top:34px">31c. The switch for one line (your wish)</h3>'
    '<p>Step 1 is always there. Step 2 is a switch: the gear, then View, then "One line for each chat". It is also in the settings, on the page Chats. Ctrl+L switches it from the keyboard. '
    'It is off for a new user. Off, a chat has two lines as today. With "A line of text" off, a row has only the name, so this switch is grey.</p>'
    '<div class="side">' + cap("The menu View under the gear", viewmenu("dark")) + cap("The same, light", viewmenu("light")) + "</div></section>")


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


def icon(paths, size=13, colour="var(--accent)"):
    """An icon of the app (Lucide): the drawing needs no file for it."""
    return (f'<svg class="ixf" width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="{colour}" stroke-width="2" stroke-linecap="round" '
            f'stroke-linejoin="round" aria-hidden="true"><path d="{paths}"/></svg>')


FLAG = "M4 22V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2c3 0 5 2 7.3 2q2 0 3.1-.8A1 1 0 0 1 20 4v10a1 1 0 0 1-.4.8A6 6 0 0 1 16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.5"
FLAG_OFF = "M16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.5M2 2l20 20M4 22V4M7.7 2q3.300 0 7.600 2 2 0 3.100-.8A1 1 0 0 1 20 4v10.300"
PIN = "M20 10c0 5-5.500 10.200-7.400 11.800a1 1 0 0 1-1.200 0C9.500 20.200 4 15 4 10a8 8 0 0 1 16 0M9 10a3 3 0 1 0 6 0 3 3 0 1 0-6 0"


def top(name, on, goal=True):
    flag = "" if goal else f' {icon(FLAG)}'
    tab = lambda word, count="": (f'<span class="tab{" on" if word == on else ""}">{word}{f"<span class=wtn>{count}</span>" if count else ""}{flag if word == "Roadmap" else ""}</span>')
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
    '<section data-part="idea-family"><h2>32. Sub-sessions that are not in Fleet (built, Fleet 0.14.0)</h2>'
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


ARROW = ('<svg width="22" height="12" viewBox="0 0 22 12" style="flex:none;align-self:center" aria-hidden="true"><path d="M1 6h18M14.5 2 19.5 6l-5 4" fill="none" '
         'stroke="{c}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"{d}/></svg>')
SOLID = ARROW.format(c="var(--ok)", d="")
AHEAD = ARROW.format(c="var(--dis)", d=' stroke-dasharray="3 3"')


def stage(kind, code, name, goal="", points=""):
    """One card of the map. done: small and green; now: large and filled; next: an outline; later: a pale outline."""
    done, total = (int(x) for x in points.split("/")) if "/" in points else (0, 0)
    foot = {"done": f'<span style="color:var(--ok)">✓ Done {points}</span>', "now": f"<b>{done} of {total} points</b>",
            "next": f"Next · {points} points", "later": "Later"}[kind]
    bar = "".join(f'<i class="{"y" if n < done else ""}"></i>' for n in range(total))
    here = '<span class="rmh">You are here</span>' if kind == "now" else ""
    return (f'<div class="rmc {kind}">{here}<div class="k">{code}</div><div class="n">{name}</div>{f"<p>{goal}</p>" if goal else ""}'
            f'<div class="f">{foot}</div>{f"<div class=rmp2>{bar}</div>" if total else ""}</div>')


def track(name, note, *cards):
    line = ""
    for at, (kind, card) in enumerate(cards):
        line += (("" if not at else SOLID if kind in ("done", "now") else AHEAD) + card)
    return f'<h4>{name}<span>{note}</span></h4><div class="rmk">{line}</div>'


def step(kind, *more):
    return kind, stage(kind, *more)


def lane(name, count, colour, *tasks):
    return (f'<div class="rmq" style="--c:{colour}"><div class="h"><i></i>{name}<span>{count}</span></div>'
            + "".join(f'<div class="t"><b>{code}</b>{text}<small>{note}</small></div>' for code, text, note in tasks) + "</div>")


def strip(name, goal, done, total, others=()):
    """The stage of now: a flat strip in blue, so that nobody takes it for the goal."""
    bar = "".join(f'<i class="{"y" if n < done else ""}"></i>' for n in range(total))
    more = f'<p>Also now: {" · ".join(f"<span class=o>{other}</span>" for other in others)}</p>' if others else ""
    return (f'<div class="rms"><div class="g">{icon(PIN, colour="var(--info)")} <span class="h">Stage now</span><span class="n">{name}</span>'
            f'<p>{goal}</p>{more}</div><div class="e"><div class="rmp2" style="margin:0 0 5px">{bar}</div>{done} of {total} points</div></div>')


def no_goal(line):
    return (f'<div class="rmn">{icon(FLAG_OFF, 26)}<div class="g"><div class="n">No goal now</div><p>{line}</p></div>'
            '<span class="nbtn">Plan a goal</span></div>')


STRIP = strip("Orders from the site", "A buyer orders without a phone call.", 2, 4, ("Changes",))
ROADMAP = (top("Garden shop", "Roadmap") + '<div class="rmp">'
           '<div class="p2r" style="margin:12px 0 0;align-items:center"><span style="width:auto">Version 4 · changed today at 14:20</span>'
           '<span class="p2b"><span class="ad">Open the board</span><span class="ad q">Open the file</span></span></div>'
           '<div class="rmg"><div class="d"><svg width="64" height="64" viewBox="0 0 64 64" aria-hidden="true"><circle cx="32" cy="32" r="27" fill="none" stroke="var(--text2)" stroke-opacity=".25" stroke-width="7"/>'
           '<circle cx="32" cy="32" r="27" fill="none" stroke="var(--accent)" stroke-width="7" stroke-linecap="round" stroke-dasharray="127 170" transform="rotate(-90 32 32)"/>'
           '<text x="32" y="37" text-anchor="middle" font-size="15" font-weight="600" fill="var(--text)">75%</text></svg></div>'
           '<div class="g"><div class="h">' + icon(FLAG) + ' Goal now</div><div class="n">The shop takes real orders</div>'
           '<p>A real buyer orders, the order reaches the shop, and the parcel leaves.</p></div>'
           '<div class="s"><b>9 of 12</b>tasks done</div><div class="s"><b style="color:var(--warn)">1</b>waits for you</div></div>' + STRIP
           + track("The shop", "3 of 6 stages done",
                   step("done", "1", "First pages", "", "4/4"), step("done", "2", "Catalog", "", "5/5"), step("done", "3", "Photos", "", "3/3"),
                   step("now", "4", "Orders from the site", "A buyer orders without a phone call.", "2/4"),
                   step("next", "5", "Reviews", "Buyers rate what they bought.", "3"), step("later", "6", "English site"))
           + track("Agents do the daily work", "1 of 4 stages done",
                   step("done", "A1", "Reads", "", "3/3"), step("now", "A2", "Changes", "An agent changes a price, with a check.", "1/3"),
                   step("next", "A3", "Risky steps ask you", "They wait for your yes.", "4"), step("later", "A4", "Night runs"))
           + '<div class="rmo"><div class="h">Stage 4: Orders from the site<span>the stage you are at</span></div>'
           '<ul class="rmt"><li class="y"><i>✓</i>An order from the site is in the list within 10 seconds</li>'
           '<li class="y"><i>✓</i>The buyer gets an e-mail with the order</li><li><i></i>The delivery price is right for 20 test addresses</li>'
           '<li><i></i>One real order is sent and paid<span class="yo">waits for you: task 12</span></li></ul></div>'
           '<h4>Work now</h4><div class="rmw">'
           + lane("Ready", 10, "var(--text2)", ("Q14", "Delivery prices for villages", "Stage 4 · small"), ("Q15", "E-mail for a cancelled order", "Stage 4 · small"))
           + lane("In work", 2, "var(--info)", ("Q12", "The payment page", "Garden shop · 40 min"), ("Q13", "Price check for agents", "Garden shop · 12 min"))
           + lane("Waits for you", 1, "var(--warn)", ("12", "Place one real order", "about 10 min"))
           + lane("Done this week", 6, "var(--ok)", ("Q11", "Order list with filters", "today"), ("Q10", "Order e-mail", "yesterday"))
           + '</div></div>')

ROAD = (
    '<section data-part="idea-roadmap"><h2>33. A Roadmap page at the right (built, Fleet 0.14.0 to 0.17.0)</h2>'
    '<p>Drawn again after a look at your real boards. Fleet draws this map by itself from the project\'s own files: the roadmap, the goal plan, the agents\' queue and your tasks. '
    'It is new each time a file changes and works without the internet. "Open the board" opens the real board in your browser.</p>'
    '<h3 style="margin-top:26px">33a. The map of the picked chat\'s project</h3>'
    '<p>Done stages are small and green, the stage of now is large and filled, later stages are only an outline. A click on a stage shows its points under the map. '
    'A task number opens the task. A long track goes on in the next row. A column of "Work now" shows four tasks and then a link such as "6 more".</p>'
    + window("dark", two["group"]("Favorites", 2) + family(False, True) + REST, ROADMAP)
    + '<h3 style="margin-top:34px">33b. The same in light</h3>'
    + window("light", two["group"]("Favorites", 2) + family(False, True) + REST, ROADMAP)
    + '<h3 style="margin-top:34px">33c. The goal and the stage are two cards, and a missing goal shows (your wish of 2026-12-24)</h3>'
    '<p>The goal is large and orange, with a ring. The stage of now is a flat blue strip with one piece for each point. The names after "Also now" are the other stages of now; a click puts one into the strip. '
    'With no active goal a card with a dashed line stands in its place, and a small flag stands at the name "Roadmap". "Plan a goal" copies the command /roadmap-plan-next-goal and opens the chat. Fleet sends nothing.</p>'
    + "".join(f'<div class="{theme} deck ix" style="width:900px;border-radius:8px;margin-top:14px">{top("Garden shop", "Roadmap", False)}<div class="rmp">'
              + no_goal("Last goal: Photos for all products, finished 3 days ago") + STRIP + "</div></div>" for theme in ("dark", "light"))
    + '<p>The grey line says what is true for the plan: "Goal waits until 6 Jan: ...", "Goal paused: ...", "Last goal: ..., finished 3 days ago", or "This project has no goal plan yet."</p>'
    '<h3 style="margin-top:34px">33d. What your board has and this page has not</h3>'
    '<table class="ixt"><tr><th></th><th>The board in the Claude artifact</th><th>The Roadmap page in Fleet</th></tr>'
    '<tr><td>Look</td><td>A large whiteboard. You zoom in to read it</td><td>One page that you can read at once, in Fleet\'s colours</td></tr>'
    '<tr><td>Up to date</td><td>After an agent refreshes it</td><td>By itself, when a file changes</td></tr>'
    '<tr><td>Move, draw, add notes</td><td>Yes</td><td>No. You only read, and open things</td></tr>'
    '<tr><td>Old versions of the roadmap</td><td>In the strip History</td><td>In the board and in the file</td></tr>'
    '<tr><td>Projects</td><td>Only those that have a board</td><td>All that have docs/roadmap.md</td></tr></table></section>')


def notion(theme, width, link, branch="feat/stripe"):
    return (f'<div class="{theme} deck" style="width:{width}px;padding:16px 20px;font-size:13px"><div style="color:var(--warn);font-weight:600">Asks you · 4 min</div>'
            f'<div style="margin-top:6px;color:var(--text2);white-space:nowrap">{branch} · Opus 5.6 · <span style="color:var(--accent)">{link} ↗</span></div>'
            '<div style="margin-top:8px;font-size:18px;line-height:25px;color:var(--text)">Which payment page should come first?</div></div>')


NOTION = (
    '<section data-part="idea-notion"><h2>34. A Notion link on the page Stats (built, Fleet 0.15.0)</h2>'
    '<p>The link opens the project\'s Notion desk (its task board) in your browser. First it was the last line of "About", where you did not find it. '
    'So it stands at the top now, in the line with the branch and the model. It is there only when the project has a desk. '
    'Fleet reads the address from the project\'s file .claude/notion-desk.json and never talks to Notion itself. The mouse on the link shows the full address.</p>'
    '<div class="side">' + cap("The top of the page Stats", notion("dark", 420, "Notion: Open the desk")) + cap("The same, light", notion("light", 420, "Notion: Open the desk"))
    + cap("With less room", notion("dark", 270, "Notion", "feat/str…")) + "</div></section>")


def keyed(theme, names, on, numbers):
    """A row of tabs, with its numbers while the key is held."""
    return (f'<div class="{theme} deck" style="width:640px"><div class="tkr">'
            + "".join(f'<span class="tab{" on" if name == on else ""}">{name}{f"<span class=tkn>{at + 1}</span>" if numbers else ""}</span>' for at, name in enumerate(names)) + "</div></div>")


TOP = ("Chats", "Waits for you", "Tasks", "News", "Servers", "Stats")
RIGHT = ("Stats", "Tasks", "Sessions", "Roadmap")
KEYS = (
    '<section data-part="idea-keys"><h2>35. Keys for the tabs (built, Fleet 0.16.0)</h2>'
    '<p>One rule: Alt is for the tabs at the top, Ctrl is for the pages at the right. Hold the key for half a second and each name shows its number. Nothing moves, and the numbers go when you let the key go.</p>'
    '<table class="ixt kyt"><tr><th></th><th>Tabs at the top</th><th>Pages at the right</th></tr>'
    '<tr><td>Next and the one before</td><td><kbd>Alt+Page Down</kbd> <kbd>Alt+Page Up</kbd>, and <kbd>Ctrl+Tab</kbd> as before</td><td><kbd>Ctrl+Page Down</kbd> <kbd>Ctrl+Page Up</kbd></td></tr>'
    '<tr><td>Open one directly</td><td><kbd>Alt+1</kbd> to <kbd>Alt+6</kbd></td><td><kbd>Ctrl+1</kbd> to <kbd>Ctrl+4</kbd></td></tr></table>'
    '<h3 style="margin-top:26px">35a. While you hold Alt</h3><div class="side">' + cap("Before", keyed("dark", TOP, "Chats", False)) + cap("Alt is held", keyed("dark", TOP, "Chats", True)) + '</div>'
    '<h3 style="margin-top:26px">35b. While you hold Ctrl</h3><div class="side">' + cap("Dark", keyed("dark", RIGHT, "Stats", True)) + cap("Light", keyed("light", RIGHT, "Stats", True)) + "</div></section>")

def photo(name, width, alt):
    """A picture that the app itself painted, with invented chats (tools/fleet-demo-shots.ps1)."""
    data = base64.b64encode((HERE.parent.parent / "marketing" / "media" / "fleet" / f"{name}.png").read_bytes()).decode()
    return f'<img src="data:image/png;base64,{data}" alt="{alt}" style="width:{width}px;display:block;border-radius:8px">'


def servers(theme):
    dot = lambda colour="var(--ok)": f'<span class="sdot" style="flex:none;width:7px;height:7px;border-radius:50%;background:{colour}"></span>'
    row = lambda name, note, end, lead="", style="": f'<div class="sr" style="{style}">{lead}<span>{name}</span><small>{note}</small><span class="e">{end}</span></div>'
    return (f'<div class="{theme} deck bl"><div class="sh" style="border:0">{FOLD}<b>server 1</b>{dot()}<span class="e">CPU 34% · RAM 61% · Disk 120 GB free · Up 12 days <b style="color:var(--warn)">Restart needed</b></span></div>'
            + "<h5>Work from the PC</h5>" + row("Garden shop", "feed import", "1 h 48 m · 2.4% · 2.6 GB")
            + row("Law library", "night index", "ran 2 h 10 m · ended well", style="opacity:.55")
            + "<h5>Claude processes</h5>" + row("Price check", "garden_shop", "12.5% · 200 MB · 1 h") + row('<span class="bad">No chat (orphan)</span>', "old_test", "0.1% · 180 MB · 2 d")
            + "<h5>Busiest</h5>" + row("postgres", "PID 299", "8.1% · 1.2 GB")
            + "<h5>Services</h5>" + row("shop-web", "Docker", "running", dot()) + row("mailer", "system", "failed", dot("var(--bad)"))
            + f'<div class="sh" style="opacity:.75">{SHUT}<b>server 2</b>{dot("var(--dis)")}<span class="e">Offline · last seen 3 h ago</span></div></div>')


def approval(theme, risky):
    button = '<span class="nbtn" style="background:#c42b1c;color:#fff">Allow anyway?</span>' if risky else '<span class="nbtn">Allow once</span>'
    warn = '<div class="bad" style="font-size:14px">This command can delete or overwrite things.</div>' if risky else ""
    return (f'<div class="{theme} deck apc"><b style="font-weight:600">Garden shop needs your approval</b><div style="margin-top:8px;font-size:14px;color:var(--text2)">Bash</div>'
            f'<pre class="{"bad" if risky else ""}">{"rm -r build/old" if risky else "npm run build"}</pre>{warn}'
            f'<div class="bs"><span>Goes to the app in 1:40 · <span style="color:var(--accent)">Answer in the app</span></span><span class="ad" style="height:24px">Deny</span>{button}</div></div>')


def handled(theme):
    return (f'<div class="{theme} deck ix" style="width:456px;padding:4px 0 8px"><div style="height:30px;line-height:30px;padding:0 12px;font-size:13px;color:var(--text2)">Nothing waits for you.</div>'
            '<div style="display:flex;height:30px;margin-top:8px;align-items:center;padding:0 10px 0 12px;border-top:1px solid var(--border)"><b style="font-size:14px;font-weight:600;color:var(--text)">Recently handled</b>'
            '<span style="margin-left:auto;font-size:12px;color:var(--text2)">2</span></div>'
            + chat(WORK, "Garden shop", "×", "Merging the photo page") + chat(IDLE, "Law library", "8 min", "Idle · Search answers in 0.4 s now.") + "</div>")


SMALL = [
    ("The chat list", "A fork that runs in a terminal is a row under its chat, with a small terminal sign before the name. Its menu has only \"Open the chat\" and \"Copy the name\"."),
    ("The chat list", "While a chat with no window opens, its line says \"Opening in the Claude app…\"."),
    ("The chat list", "With \"Only open windows\" on, a chat with no window has a small crossed-out window after its name."),
    ("The chat list", "A chat whose own job runs on a server has the server sign as a thin outline. Its line says \"Runs on server 1: feed import · 1 h 48 m\"."),
    ("The chat list", "The small digit boxes of section 9 are gone. Only the Quick access number is there. The search hint says \"N and 0–9 keep their keys\"."),
    ("Moving marks", "They stand still after a minute with no key or mouse, and go on with the next input."),
    ("News", "A folded group with a reply you have not seen has an orange dot before its count. The lines \"Waits for you\" and \"Last 24 hours\" fold too."),
    ("Icons of chats", "While no chat has an icon, no place is kept for one. A click on an emoji saves it and closes the window. \"Remove the icon\" is grey when there is none. The box has an orange frame only while you can type into it. \"Save\" is an outlined button."),
    ("Menus", "A menu inside a menu opens beside it in its own small window, at the left when there is no room at the right."),
    ("Quick access letters", "Under each letter stands the name of what holds it, cut to the width."),
    ("The pin", "Its tip says \"Stay on top (Ctrl+T)\"."),
    ("The tray", "The icon has a red count of the chats that wait for you, up to \"9+\". With only new replies its tip says \"4 new replies\"."),
    ("Notices", "When something fails, the notice says what you can do: \"Fleet cannot open … in the Claude app: it has no chat there. Open it where it runs.\""),
    ("WinCraft's palette", "\"cc\" and a space searches only the chats."),
    ("Settings", "The top line stays while you scroll and has a search box with \"2 of 45 settings and hotkeys\". The card has three settings: how long it holds a question, its width and its text size."),
    ("A task with options", "A click on the picked option clears it (Fleet 0.18.2), and so does Enter or Space on it. Its tip says \"Click again to clear\". The end card then says \"You went through every step.\" when all steps are ticked, and it is gone when a step is open. A double-click only picks."),
    ("A PC that cannot draw the windows", "Windows' own message box says so at the start. There is nothing to draw."),
]

def link_notice(theme):
    """The notice link_notice.rs paints: 500 px wide, it stays until a click."""
    sign = ('<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2 14.5 13.5H1.5z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>'
            '<path d="M8 6.3v3.4M8 11.3v.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></svg>')
    return (f'<div class="{theme} deck lkn"><span class="lki">{sign}</span><div><small>Fleet</small><b>Claude\'s questions do not reach Fleet</b>'
            '<span>wincraft.exe is gone. Repair connects Fleet in its place.</span></div><span class="lkb">Repair</span></div>')


def link_rows(theme):
    row = lambda name, more, button: f'<div class="n9r" style="padding:8px 0"><span>{name}<small>{more}</small></span><span class="sbtn" style="flex:none">{button}</span></div>'
    return (f'<div class="{theme} deck n9set" style="width:620px"><h4>Chats</h4><div class="n9hd">Claude Code</div>'
            + row("Claude Code hook", "Connected to Claude Code by WinCraft. One connection serves Fleet and WinCraft, and Disconnect stops it for both.", "Disconnect from Claude Code")
            + row("Connection through WinCraft", "Claude Code starts WinCraft, and WinCraft tells Fleet. Without WinCraft\'s program Fleet hears nothing.", "Move to Fleet") + "</div>")


BUILT = (
    '<section data-part="idea-built"><h2>36. Built parts that had no drawing (as they are on 2026-12-24)</h2>'
    '<p>These parts were built straight from your words. This section brings the design in line with the app. The two photos are painted by Fleet itself with invented chats.</p>'
    '<h3 style="margin-top:26px">36a. The question card and the approval card</h3><div class="side">'
    + cap("A question (photo)", photo("answer-dark", 560, "The question card: a question with three answers and a field for your own")) + cap("An approval", approval("dark", False)) + "</div>"
    '<div class="side">' + cap("A risky command: the first click asks again", approval("dark", True)) + cap("The same, light", approval("light", True)) + "</div>"
    '<p>The card is 720 px wide, and its main text is 15 px. Both can be changed in the settings. A long question scrolls inside the card. '
    'With several questions "1 of 3" stands at the right, and the buttons are Back, Next and Send all. The tab "Waits for you" shows the same controls under the row of the chat.</p>'
    '<h3 style="margin-top:34px">36b. The tab Servers</h3><div class="side">' + cap("Dark", servers("dark")) + cap("Light", servers("light")) + "</div>"
    '<p>One card for each server. Fleet only reads the servers. A red number on the tab counts problems: a server that is offline, a service that failed, a Claude process with no chat.</p>'
    '<h3 style="margin-top:34px">36c. "Recently handled" on the tab Waits for you</h3><div class="side">' + cap("The mouse is on the first row", handled("dark")) + cap("Light", handled("light")) + "</div>"
    '<p>At most 10 chats, newest first. The × takes one out of this list. The chat itself does not change.</p>'
    '<h3 style="margin-top:34px">36d. Sort and hide on the tab Tasks</h3><div class="side">' + cap("The tab Tasks (photo)", photo("tasks-dark", 460, "The tab Tasks with the button Sort and Hide project"))
    + "</div><p>The orders are Latest chat, Most ready tasks, Recently changed list, Oldest task first and Name A-Z. Hidden and old projects are in a closed line at the bottom, \"Old and hidden projects\".</p>"
    '<h3 style="margin-top:34px">36e. Small rules</h3><table class="ixt"><tr><th>Where</th><th>How it is built</th></tr>'
    + "".join(f"<tr><td style='white-space:nowrap'>{a}</td><td>{b}</td></tr>" for a, b in SMALL) + "</table>"
    '<h3 style="margin-top:34px">36f. The connection to Claude Code (built 2026-12-25, for the next Fleet version)</h3><div class="side">'
    + cap("The notice", link_notice("dark")) + cap("The same, light", link_notice("light")) + "</div>"
    '<p>It comes when the program that Claude Code starts is gone, for example when an antivirus program took it away. It shows once and stays until you click it. "Repair" connects Fleet in its place. Nothing in your settings changes before that click.</p>'
    '<div class="side">' + cap("Settings, Chats: two rows", link_rows("dark")) + cap("The same, light", link_rows("light")) + "</div>"
    '<p>The second row is only in Fleet, and only while the connection goes through WinCraft. One connection still serves both apps after the move.</p></section>')

SIZES = {"@two0@": "", "@two1@": "", "@one1@": ""}


def sections():
    """The heights in 31a are measured in a browser and written here."""
    text = SPACE
    for key, value in zip(SIZES, MEASURED):
        text = text.replace(key, value)
    return text + FAMILY + ROAD + NOTION + KEYS + BUILT


MEASURED = ("1186", "1020", "732")

if __name__ == "__main__":
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="idea-[a-z]+">.*?</section>', "", page, flags=re.S)
    page = re.sub(r"/\*ideas\*/.*?/\*end ideas\*/", "", page, flags=re.S)
    page = page.replace("</style>", "/*ideas*/" + CSS + "/*end ideas*/</style>", 1)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    PAGE.write_text(page[:rules] + sections() + page[rules:], encoding="utf8", newline="\n")
