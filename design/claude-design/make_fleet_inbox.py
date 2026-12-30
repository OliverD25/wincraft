"""Puts section 39 into Fleet.dc.html: options for the Inbox, the list by newest message, sub-sessions and Claude Projects.

Options only, nothing is chosen yet. All chats are invented. Run from the repo
root, after make_fleet_chattabs.py and before make_fleet_nav.py:
python -I -X utf8 design/claude-design/make_fleet_inbox.py
Safe to run twice."""
import re
from pathlib import Path

PAGE = Path(__file__).parent / "Fleet.dc.html"

CSS = """<style>
.ibx{width:810px;box-sizing:border-box;background:#1c1a19;color:#f3f2f2;border:1px solid #444141;border-radius:8px;overflow:hidden;font:13px/16px 'Segoe UI Variable Text','Segoe UI',sans-serif;position:relative}
.ibx.xn{width:441px}
.ibx *{box-sizing:border-box}
.ibx .xtop{height:32px;display:flex;align-items:center;gap:10px;padding:0 12px;border-bottom:1px solid #444141;background:#262322}
.ibx .xtop b{font-weight:600}.ibx .xsp{flex:1}
.ibx .xcnt{display:inline-flex;align-items:center;gap:4px}
.ibx .xwb{color:#bab6b6;font-size:14px;width:18px;text-align:center}
.ibx .xcols{display:flex}
.ibx .xlft{width:439px;border-right:1px solid #444141;flex:none}
.ibx .xrgt{flex:1;min-width:0;background:#1c1a19}
.ibx .xtbs{height:32px;display:flex;align-items:stretch;gap:16px;padding:0 12px;border-bottom:1px solid #444141;color:#bab6b6}
.ibx .xtbs>span{display:inline-flex;align-items:center;gap:5px;white-space:nowrap}
.ibx .xtbs .xon{color:#f3f2f2;box-shadow:inset 0 -2px #e1ad66;font-weight:600}
.ibx .xbd{min-width:18px;height:18px;border-radius:9px;background:#e1ad66;color:#1c1a19;font-weight:600;font-size:12px;line-height:18px;text-align:center;padding:0 5px;display:inline-block}
.ibx .xbd.xhot{background:#e88a4a}
.ibx .xgh{height:28px;display:flex;align-items:center;gap:7px;padding:0 12px 0 10px;font-weight:600}
.ibx .xgh+.xr{margin-top:0}.ibx .xgh i{font-style:normal;font-weight:400;color:#7d7979;margin-left:auto;font-size:12px}
.ibx .xgh.xln{border-top:1px solid #444141;margin-top:4px}
.ibx .xr{height:36px;display:flex;align-items:center;gap:8px;padding:0 12px 0 14px}
.ibx .xr.xin{padding-left:40px}
.ibx .xr.xpk{background:#3d3224;box-shadow:inset 0 0 0 1px #e1ad66}
.ibx .xr>svg,.ibx .xtg>svg{flex:none}
.ibx .xbo{flex:1;min-width:0}
.ibx .xl{display:flex;align-items:center;gap:6px;height:17px}
.ibx .xnm{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:0 1 auto}
.ibx .xnm.xw{flex:1 1 0;min-width:0}
.ibx .xtx{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;color:#bab6b6;font-size:12px;flex:1 1 0;min-width:0}
.ibx .xtm{color:#bab6b6;font-size:12px;width:44px;text-align:right;flex:none;margin-left:auto}
.ibx .xtg{display:inline-flex;align-items:center;gap:4px;height:17px;border-radius:4px;background:#2d2b2b;border:1px solid #444141;padding:0 6px 0 4px;font-size:12px;line-height:15px;color:#dedada;flex:none;max-width:118px;white-space:nowrap}
.ibx .xtg.xq{border-color:#e88a4a;color:#f3f2f2}
.ibx .xtg.xd{border-color:#6f9563}
.ibx .xbt{color:#7d7979;border:1px solid #6b6868;border-radius:4px;font-size:12px;line-height:14px;padding:0 4px}
.ibx .xpg{padding:16px 18px}
.ibx .xpg h4{margin:0;font-size:17px;line-height:22px;font-weight:600;display:flex;gap:8px;align-items:center}
.ibx .xbtn{display:inline-block;background:#e1ad66;color:#1c1a19;font-weight:600;border-radius:4px;padding:6px 14px;margin-top:12px}
.ibx .xst{display:flex;flex-wrap:wrap;gap:6px;padding:10px 18px;border-bottom:1px solid #444141;background:#262322}
.ibx .xst span{display:inline-flex;gap:6px;align-items:center;height:26px;padding:0 10px;border-radius:5px;border:1px solid #444141;background:#2d2b2b;white-space:nowrap}
.ibx .xst .xon{border-color:#e1ad66;background:#3d3224}
.ibx .xpop{position:absolute;right:10px;top:36px;width:440px;background:#262322;border:1px solid #6b6868;border-radius:8px;box-shadow:0 10px 30px #000a;overflow:hidden;padding-bottom:6px}
.ibx .xibr{height:36px;display:flex;align-items:center;gap:8px;padding:0 12px 0 14px;font-weight:600;background:#262322;border-bottom:1px solid #444141}
.ibc{max-width:810px;margin:0 0 8px}
.ibp{color:#8fbf7f}.ibm{color:#e07a6d}
</style>"""


def mark(kind):
    body = {
        "work": '<circle cx="7" cy="7" r="5" fill="none" stroke="#8fb0d0" stroke-opacity=".3" stroke-width="2"/><path d="M7 2a5 5 0 0 1 5 5" fill="none" stroke="#8fb0d0" stroke-width="2" stroke-linecap="round"/>',
        "asks": '<circle cx="7" cy="7" r="6" fill="#e88a4a"/><path d="M5.2 5.6a1.9 1.9 0 1 1 2.6 1.7c-.5.2-.8.5-.8 1" fill="none" stroke="#1c1a19" stroke-width="1.4" stroke-linecap="round"/><circle cx="7" cy="10.3" r=".9" fill="#1c1a19"/>',
        "done": '<circle cx="7" cy="7" r="6" fill="#8fbf7f"/><path d="M4.3 7.2l1.9 1.9 3.5-3.9" fill="none" stroke="#1c1a19" stroke-width="1.6"/>',
        "idle": '<circle cx="7" cy="7" r="4.6" fill="none" stroke="#7d7979" stroke-width="1.6"/>',
    }[kind]
    return f'<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">{body}</svg>'


BOX = '<svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true"><path d="M2 4.5l5-2.5 5 2.5v5l-5 2.5-5-2.5zM2 4.5l5 2.5 5-2.5M7 7v5" fill="none" stroke="#bab6b6" stroke-width="1.2"/></svg>'
TRAY = '<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><path d="M2 9l2-6h8l2 6v4H2zM2 9h3.5l1 2h3l1-2H14" fill="none" stroke="#f3f2f2" stroke-width="1.3" stroke-linejoin="round"/></svg>'
FOLD = '<svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M2 3.5l3 3 3-3" fill="none" stroke="#bab6b6" stroke-width="1.4"/></svg>'
STAR = '<span style="color:#e1ad66">★</span>'

FAV = [
    ("Garden shop", "work", "Running the tests", "4 min", [("Design", "done")]),
    ("Law library", "idle", "Last: The search finds the old laws too, also by number.", "3 h", [("Tasks", "asks")]),
    ("News desk", "idle", "Last: All ten sources are read every morning.", "6 h", []),
]
SHOPS = [
    ("Seed store", "asks", "Which tax rate should the checkout use?", "12 min", []),
    ("Tool rental", "idle", "Last: The calendar shows the free days.", "2 d", []),
]
ALL = [
    ("Photo tagger", "work", "Editing a file", "1 min", [("Lab", "work"), ("Lab 2", "done")]),
    ("Weather app", "asks", "Which database should keep the forecasts?", "8 min", []),
    ("Travel diary", "done", "The map page is ready.", "25 min", []),
    ("Recipe box", "idle", "Last: The recipes print on one page each.", "2 h", [("Shopping list", "idle")]),
    ("Invoice reader", "idle", "Last: 38 of 40 invoices are read correctly.", "5 h", []),
    ("Chess trainer", "idle", "Last: The hints show one move only.", "1 d", []),
    ("Music player", "idle", "Last: The list keeps its order now.", "2 d", []),
    ("Home server", "idle", "Last: The backup runs at night.", "4 d", []),
    ("Old blog move", "idle", "Last: All 212 posts are moved.", "9 d", []),
    ("Budget sheet", "idle", "Last: The totals are right.", "12 d", []),
]
PICK = "Photo tagger"


def tag(name, kind):
    look = {"asks": " xq", "done": " xd"}.get(kind, "")
    return f'<span class="xtg{look}">{mark(kind)}{name}</span>'


def row(chat, how, picked=True, inside=False):
    name, kind, text, time, subs = chat
    cls = "xr" + (" xpk" if picked and name == PICK else "") + (" xin" if inside else "")
    tags = "".join(tag(*s) for s in subs)
    if how == "C":
        tags = '<span style="display:inline-flex;gap:3px">' + "".join(mark(k) for _, k in subs) + "</span>" if subs else ""
    first = f'<span class="xnm">{name}</span>' + (f'<span class="xsp"></span>{tags}' if how in "AC" else "")
    second = f'<span class="xtx">{text}</span>' + (tags if how == "B" else "")
    return (f'<div class="{cls}">{mark(kind)}<div class="xbo"><div class="xl">{first}<span class="xtm">{time}</span></div>'
            f'<div class="xl">{second}</div></div></div>')


def group(words, count, line=False, star=False):
    return f'<div class="xgh{" xln" if line else ""}">{FOLD}{STAR if star else ""}<span>{words}</span><i>{count}</i></div>'


def chats(how):
    return (group("Favorites", 3, star=True) + "".join(row(c, how) for c in FAV)
            + group("Shops", 2, True) + "".join(row(c, how) for c in SHOPS)
            + group("All chats", len(ALL), True) + "".join(row(c, how) for c in ALL))


def today():
    """The list as Fleet 0.25 shows it: sub-sessions on lines of their own, folder groups, cold chats."""
    def fam(chat):
        out = row((*chat[:4], []), "A")
        for sub, kind in chat[4]:
            words = {"asks": "May I close the three old tasks?", "done": "The new icons are on the page.", "work": "Running a command", "idle": "Last: Sorted by shop."}[kind]
            out += row((f"{chat[0]} {sub}", kind, words, chat[3], []), "A", False, True)
        return out
    pick = {c[0]: c for c in ALL}
    out = group("Favorites", 3, star=True) + "".join(map(fam, FAV)) + group("Shops", 2, True) + "".join(map(fam, SHOPS))
    for folder, names in (("New", ("Recipe box", "Travel diary", "Photo tagger")), ("weather-app", ("Weather app",)), ("invoice-bot", ("Invoice reader",)), ("chess", ("Chess trainer",)), ("music", ("Music player",))):
        out += group(folder, len(names), True) + "".join(fam(pick[n]) for n in names)
    return out + '<div class="xgh xln" style="color:#8fb0d0;font-weight:400">' + FOLD + "Cold chats 3</div>"


def tabs(on="Chats", inbox=True, extra="", old=False):
    items = [("Chats", ""), ("Waits for you", '<span class="xbd xhot">6</span>'), ("Tasks", '<span class="xbd">9</span>'), ("News", '<span class="xbd">3</span>'), ("Servers", ""), ("Stats", "")] if old else (
        [("Chats", "")] + ([("Inbox", '<span class="xbd xhot">6</span>')] if inbox else []) + ([(extra, "")] if extra else []) + [("Tasks", '<span class="xbd">9</span>'), ("Servers", ""), ("Stats", "")])
    return '<div class="xtbs">' + "".join(f'<span{" class=xon" if n == on else ""}>{n}{b}</span>' for n, b in items) + "</div>"


def top(right=""):
    return ('<div class="xtop"><b>Fleet</b>' + f'<span class="xcnt">{mark("asks")}3</span><span class="xcnt">{mark("work")}3</span><span class="xcnt">{mark("done")}3</span><span class="xsp"></span>'
            + right + '<span class="xwb">⚙</span><span class="xwb">–</span><span class="xwb">□</span><span class="xwb">×</span></div>')


def page(strip=False, height=0):
    bar = ""
    if strip:
        bar = f'<div class="xst"><span class="xon">{mark("work")}Main chat</span><span>{mark("work")}Photo tagger Lab</span><span>{mark("done")}Photo tagger Lab 2</span></div>'
    return (f'<div class="xrgt"><div class="xtbs"><span class="xon">{mark("work")}Photo tagger</span><span>{mark("asks")}Weather app</span></div>{bar}'
            f'<div class="xpg"><h4>{mark("work")}Photo tagger</h4><div style="display:flex;gap:16px;margin:12px 0 16px;color:#bab6b6"><span style="color:#f3f2f2;border-bottom:2px solid #e1ad66;padding-bottom:4px">Stats</span><span>Tasks</span><span>Sessions</span></div>'
            '<div style="color:#8fb0d0;font-weight:600">Working · 1 min</div><div style="font-size:16px;line-height:22px;margin-top:8px">Editing a file</div><span class="xbtn">Open the chat</span></div></div>')


def window(left, right, bar="", over=""):
    return f'<div class="ibx">{top(bar)}<div class="xcols"><div class="xlft">{left}</div>{right}</div>{over}</div>'


def narrow(body):
    return f'<div class="ibx xn">{body}</div>'


def option(letter, words, good, bad, body, pick=False):
    star = ' <span style="color:#e1ad66">(my pick)</span>' if pick else ""
    return (f'<div style="margin-top:22px" data-o="{letter}"><div class="cap" style="font-size:15px"><b>{letter}. {words}</b>{star}</div>'
            f'<p class="ibc"><span class="ibp">Good:</span> {good}<br><span class="ibm">Costs:</span> {bad}</p>{body}</div>')


def inbox_rows():
    asks = [("Weather app", "asks", "Which database should keep the forecasts?", "8 min", []), ("Seed store", "asks", "Which tax rate should the checkout use?", "12 min", []), ("Law library › Tasks", "asks", "May I close the three old tasks?", "40 min", [])]
    news = [("Photo tagger › Lab 2", "done", "The second try finds 9 of 10 faces.", "6 min", []), ("Garden shop › Design", "done", "The new icons are on the page.", "18 min", []), ("Travel diary", "done", "The map page is ready.", "25 min", [])]
    return (group("Asks you", 3) + "".join(row(c, "A", False) for c in asks)
            + '<div class="xgh xln">' + FOLD + '<span>New replies</span><i style="color:#e1ad66">Mark all seen</i></div>' + "".join(row(c, "A", False) for c in news)
            + '<div class="xgh xln" style="color:#bab6b6;font-weight:400">' + '<span style="display:inline-block;transform:rotate(-90deg);line-height:0">' + FOLD + "</span><span>Handled and older replies</span><i>14</i></div>")


def build():
    sub = ("<h3 style='margin-top:26px'>39a. Where the sub-sessions go</h3>"
           "<p class='ibc'>Each window is 810 px wide, as your upright one. A sub-session's name is cut to what differs from its main chat: \"Photo tagger Lab\" becomes \"Lab\". A click on it shows that sub-session at the right.</p>"
           + '<div style="margin-top:14px"><div class="cap" style="font-size:15px"><b>Today, to compare</b>: sub-sessions on lines of their own, folder groups, Cold chats</div>' + window(tabs(old=True) + today(), page()) + "</div>"
           + option("A", "Small tags at the end of the name's line", "no extra line. The grey text stays whole.", "a long chat name is cut earlier. Two tags fit, then \"+1\".", window(tabs() + chats("A"), page()))
           + option("B", "Small tags at the end of the grey text's line", "no extra line. The chat's name keeps its whole line, and three tags fit.", "the grey text is cut earlier, only in rows with sub-sessions.", window(tabs() + chats("B"), page()), True)
           + option("C", "A strip above the page at the right", "whole names, and room for many. The list is the calmest.", "names show only for the chat you picked. In the list you see only the marks.", window(tabs() + chats("C"), page(True))))
    how = "B"
    pop = f'<div class="xpop"><div class="xgh" style="height:34px;font-size:14px">Inbox<i>Ctrl+I</i></div>{inbox_rows()}</div>'
    button = f'<span class="xcnt" style="background:#3d3224;border:1px solid #e1ad66;border-radius:5px;padding:2px 7px">{TRAY}<span class="xbd xhot">6</span></span>'
    inbox = ("<h3 style='margin-top:40px'>39b. Where the Inbox button goes</h3>"
             "<p class='ibc'>What is inside is the same in all three: first the chats that ask you, then the new replies, then what is handled. It takes the place of the tabs Waits for you and News.</p>"
             + option("1", "A tab, right after Chats", "it stands where Waits for you stands now, with the same key Alt+2. You go down the Inbox at the left and read each chat at the right.", "while the Inbox is open, you do not see the chat list.", window(tabs("Inbox") + inbox_rows(), page()), True)
             + option("2", "A button in the title row, as in Discord", "it opens over the window from every tab, and closes with Esc. One tab less in the row.", "it covers the page at the right while it is open, and it is one more button in the title row.", window(tabs(inbox=False) + chats(how), page(), button, pop))
             + option("3", "A line on top of the chat list", "the count is always the first thing in the list, near the chats.", "it takes one line, and it is not there on the other tabs.",
                      window(tabs(inbox=False) + f'<div class="xibr">{TRAY}<span>Inbox</span><span class="xtx" style="font-weight:400">3 ask you, 3 new replies</span><span class="xbd xhot">6</span></div>' + chats(how), page())))
    plans = ("Kitchen plans", "asks", "as of 8 minutes ago", "14 min", [("Tiles", "asks"), ("Lights", "work")])
    prow = row(plans, "B", False).replace("Kitchen plans</span>", f'Kitchen plans</span>{BOX}<span class="xbt">beta</span>')
    second = row(("Reading club", "idle", "as of 2 hours ago", "3 h", []), "B", False).replace("Reading club</span>", f'Reading club</span>{BOX}<span class="xbt">beta</span>')
    some = lambda a, b: "".join(row(c, "B", False) for c in ALL[a:b])
    projects = ("<h3 style='margin-top:40px'>39c. Where the Claude Projects go</h3>"
                "<p class='ibc'>Only the list is drawn here. The threads of a project look like sub-sessions, because they are the same idea.</p>"
                + option("x", "As rows in All chats", "one list for everything. A project moves up with its newest message, and its threads are tags.", "projects are not together in one place. The box and \"beta\" tell them apart.", narrow(tabs() + group("All chats", 12) + some(0, 2) + prow + some(2, 4) + second + some(4, 6)), True)
                + option("y", "A tab of their own", "projects are together, with room for each thread's text.", "one more tab, and one more place to look.",
                         narrow(tabs("Projects", extra="Projects") + prow.replace('<span class="xtg xq">', '<span class="xtg xq" style="display:none">').replace('<span class="xtg">', '<span class="xtg" style="display:none">')
                                + row(("Tiles", "asks", "Needs your answer", "14 min", []), "A", False, True) + row(("Lights", "work", "Working", "20 min", []), "A", False, True) + second))
                + option("z", "A group above All chats", "together, and near your own groups. No new tab.", "it takes lines above your chats, also when nothing is new there.",
                         narrow(tabs() + group("Shops", 2) + "".join(row(c, "B", False) for c in SHOPS) + group("Claude Projects", 2, True) + prow + second + group("All chats", 10, True) + some(0, 4))))
    return ('<section data-part="inbox-1230">' + CSS + "<h2>39. Inbox, a list like a messenger, sub-sessions (options, 2026-12-30)</h2>"
            "<p class='ibc'>Decided so far: Waits for you and News become one Inbox. Favorites stay on top in your own order, then the groups you named, then all other chats, newest message first. "
            "A chat moves up when you write to it, when its reply is finished and when it asks you, also when that happens in one of its sub-sessions. Cold chats and the automatic folder groups go away.</p>" + sub + inbox + projects + "</section>")


if __name__ == "__main__":
    text = PAGE.read_text(encoding="utf8")
    text = re.sub(r'<section data-part="inbox-1230">.*?</section>', "", text, flags=re.S)
    rules = text.rfind("<section", 0, text.index("<h2>Rules"))
    PAGE.write_text(text[:rules] + build() + text[rules:], encoding="utf8", newline="\n")
