"""Puts section 39 into Fleet.dc.html: the Inbox, the list by newest message, sub-sessions at the right and the tab Projects.

Approved by the creator on 2026-12-30 (stage D15). All chats are invented. Run
from the repo root, after make_fleet_chattabs.py and before make_fleet_nav.py:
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
FOLD = '<svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M2 3.5l3 3 3-3" fill="none" stroke="#bab6b6" stroke-width="1.4"/></svg>'
STAR = '<span style="color:#e1ad66">★</span>'
FORK = '<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 2v8M3 6h4a2 2 0 0 0 2-2V2" fill="none" stroke="#7d7979" stroke-width="1.3"/></svg>'
EYE = '<path d="M1 7s2.2-4 6-4 6 4 6 4-2.2 4-6 4-6-4-6-4z" fill="none" stroke="{c}" stroke-width="1.2"/><circle cx="7" cy="7" r="1.8" fill="{c}"/>'
AUTO, SHOW, HIDE = "auto", "show", "hide"

# name, state, text, time, sub-sessions (name, state, text, time, the user's choice)
CHATS = [
    ("Photo tagger: roadmap and stage 1", "work", "Editing a file", "1 min", [
        ("Lab", "asks", "Which of the two models should I keep?", "4 min", AUTO),
        ("Tasks&Design", "idle", "Last: The three icons are on the page.", "3 h", SHOW),
        ("Old lab", "idle", "Last: The first model finds 7 of 10 faces.", "6 d", AUTO),
        ("Night run", "work", "Running a command", "2 min", HIDE)]),
    ("Weather app", "asks", "Which database should keep the forecasts?", "8 min", []),
    ("Garden shop master session", "idle", "Last: The new checkout is live and tested on a phone.", "2 h", [
        ("Tasks&Design", "done", "Section 12 has the new cart page.", "25 min", AUTO)]),
    ("Travel diary", "idle", "Last: The map page is ready.", "5 h", []),
    ("Law library", "idle", "Last: The search finds the old laws too, also by number.", "1 d", [
        ("city-first address search", "idle", "Last: The list starts with the city.", "1 d", AUTO),
        ("Tasks", "idle", "Last: Two tasks are closed.", "2 d", AUTO)]),
    ("Recipe box", "idle", "Last: The recipes print on one page each.", "2 d", []),
    ("Old blog move", "idle", "Last: All 212 posts are moved.", "9 d", []),
]


def num(n):
    return f'<span style="flex:none;display:inline-block;width:20px;height:20px;border-radius:10px;background:#6cb2f2;color:#141312;font:700 13px/20px Segoe UI;text-align:center">{n}</span>'


def key(k):
    return f'<span style="display:inline-block;border:1px solid #e1ad66;border-bottom-width:3px;border-radius:5px;padding:0 8px;font:600 14px/20px Segoe UI;background:#2d2b2b;color:#f3f2f2">{k}</span>'


def eye(choice, listed):
    """In the list if bright, not in it if struck through; a dot: your own choice."""
    color = "#e1ad66" if choice != AUTO else "#7d7979"
    line = "" if listed else f'<path d="M2 12L12 2" stroke="{color}" stroke-width="1.3"/>'
    return f'<svg width="14" height="14" viewBox="0 0 14 14" style="flex:none" aria-hidden="true">{EYE.format(c=color)}{line}</svg>'


def listed(sub):
    return sub[4] == SHOW or (sub[4] == AUTO and sub[1] != "idle")


def group(words, count, line=False, star=False):
    return f'<div class="xgh{" xln" if line else ""}">{FOLD}{STAR if star else ""}<span>{words}</span><i>{count}</i></div>'


def row(name, kind, text, time, sign="", picked=False, style=""):
    return (f'<div class="xr{" xpk" if picked else ""}" style="{style}">{mark(kind)}<div class="xbo"><div class="xl"><span class="xnm">{name}</span>{sign}<span class="xtm">{time}</span></div>'
            f'<div class="xl"><span class="xtx">{text}</span></div></div></div>')


def thin(sub, sign=""):
    return (f'<div class="xr" style="height:22px;padding-left:40px">{mark(sub[1])}<span class="xnm" style="max-width:60%">{sub[0]}</span>'
            f'<span class="xtx">{sub[2]}</span>{sign}<span class="xtm">{sub[3]}</span></div>')


def chat(c, picked=False, sign="", notes=None):
    count = f'<span style="display:inline-flex;align-items:center;gap:2px;color:#7d7979;font-size:12px">{FORK}{len(c[4])}</span>' if c[4] else ""
    return row(*c[:4], count + sign, picked) + "".join(thin(s, (notes or {}).get(s[0], "")) for s in c[4] if listed(s))


def tabs(on="Chats"):
    items = [("Chats", ""), ("Inbox", '<span class="xbd xhot">4</span>'), ("Tasks", '<span class="xbd">9</span>'), ("Projects", ""), ("Servers", ""), ("Stats", "")]
    return '<div class="xtbs">' + "".join(f'<span{" class=xon" if n == on else ""}>{n}{b}</span>' for n, b in items) + "</div>"


def left(pick, notes=False):
    signs = {"Lab": num(1), "Tasks&Design": num(2)} if notes else {}
    out = tabs() + group("Favorites", 2, star=True)
    for at, c in enumerate(CHATS):
        if at == 2:
            out += group("All chats", len(CHATS) - 2, True)
        out += chat(c, at == pick, num(3) if notes and at == 4 else "", signs if at == 0 else None)
    return out


def right(at, stand=None, fold=False, notes=False, menu=False):
    c = CHATS[at]
    name, kind, text, time = c[:4] if stand is None else (c[0] + " › " + c[4][stand][0], *c[4][stand][1:4])
    words, color = {"work": ("Working", "#8fb0d0"), "asks": ("Asks you", "#e88a4a"), "done": ("Done", "#8fbf7f"), "idle": ("Idle", "#bab6b6")}[kind]
    short = c[0].split(":")[0]
    arrow = f'<span style="display:inline-block;transform:rotate(-90deg);line-height:0">{FOLD}</span>' if fold else FOLD
    subs = "" if fold else "".join(row(*s[:4], '<span class="xsp"></span>' + eye(s[4], listed(s)), n == stand, "padding:0 14px 0 16px") for n, s in enumerate(c[4]))
    pop = ""
    if menu:
        line = lambda words, keys="", on=False: f'<div style="display:flex;gap:10px;height:26px;align-items:center;padding:0 12px{";background:#3d3224" if on else ""}"><span style="width:12px;color:#e1ad66">{"✓" if words == "Automatic" else ""}</span><span>{words}</span><span style="margin-left:auto;color:#7d7979">{keys}</span></div>'
        pop = ('<div style="position:absolute;right:26px;bottom:26px;width:250px;background:#2d2b2b;border:1px solid #6b6868;border-radius:6px;padding:4px 0;box-shadow:0 8px 24px #000a">'
               + line("Open the chat", "Ctrl+Enter") + '<div style="border-top:1px solid #444141;margin:4px 0"></div>' + line("Show in the list", "H", True) + line("Hide from the list", "H") + line("Automatic") + "</div>")
    box = (f'<div style="flex:1"></div><div style="border-top:1px solid #6b6868;background:#211f1e;padding-bottom:{0 if fold else 6}px"><div class="xgh" style="padding:0 14px 0 12px">{arrow}<span>Sub-sessions of {short}</span>{num(4) if notes else ""}<i>{len(c[4])}</i></div>{subs}</div>') if c[4] else ""
    return (f'<div class="xrgt" style="display:flex;flex-direction:column"><div class="xtbs"><span class="xon">{mark(kind)}{short if stand is None else c[4][stand][0]}</span></div>'
            f'<div style="padding:12px 16px"><div style="font-size:16px;line-height:21px;font-weight:600">{name}</div><div style="display:flex;gap:16px;color:#bab6b6;margin-top:8px"><span style="color:#f3f2f2;border-bottom:2px solid #e1ad66;padding-bottom:4px">Stats</span><span>Tasks</span><span>Roadmap</span></div>'
            f'<div style="color:{color};font-weight:600;margin-top:10px">{words} · {time}</div><div style="font-size:15px;line-height:20px;margin-top:2px">{text}</div></div>{box}{pop}</div>')


def window(a, b):
    return f'<div class="ibx"><div class="xcols"><div class="xlft">{a}</div>{b}</div></div>'


def step(words, body, picture):
    return f'<div class="cap" style="font-size:15px;margin-top:22px"><b>{words}</b></div><p class="ibc">{body}</p>{picture}'


def inbox():
    asks = [("Photo tagger: roadmap and stage 1 › Lab", "asks", "Which of the two models should I keep?", "4 min"), ("Weather app", "asks", "Which database should keep the forecasts?", "8 min")]
    news = [("Garden shop master session › Tasks&Design", "done", "Section 12 has the new cart page.", "25 min"), ("Travel diary", "done", "The map page is ready.", "5 h")]
    return (tabs("Inbox") + group("Asks you", 2) + "".join(row(*c, picked=n == 1) for n, c in enumerate(asks))
            + f'<div class="xgh xln">{FOLD}<span>New replies</span><i style="color:#e1ad66">Mark all seen</i></div>' + "".join(row(*c) for c in news)
            + f'<div class="xgh xln" style="color:#bab6b6;font-weight:400"><span style="display:inline-block;transform:rotate(-90deg);line-height:0">{FOLD}</span><span>Handled and older replies</span><i>14</i></div>')


def projects():
    beta = BOX + '<span class="xbt">beta</span>'
    return ('<div class="ibx xn">' + tabs("Projects") + row("Kitchen plans", "asks", "as of 8 minutes ago", "14 min", beta)
            + thin(("Tiles", "asks", "Needs your answer", "14 min")) + thin(("Lights", "work", "Working", "20 min"))
            + row("Reading club", "idle", "as of 2 hours ago", "3 h", beta) + "</div>")


def build():
    subs = ("<h3 style='margin-top:26px'>39a. The list and the sub-sessions</h3>"
            + step("You pick a chat with four sub-sessions",
                   f'{num(1)} "Lab" asks you, so Fleet gives it a thin line. {num(2)} "Tasks&Design" is quiet, but you told Fleet to show it. {num(3)} Law library has two quiet ones: only the number.<br>{num(4)} All sub-sessions of the picked chat, never those of another chat. The eye says whether one stands in the left list; an eye in the accent colour is your own choice.',
                   window(left(0, True), right(0, notes=True)))
            + step("Show or hide one yourself", f'A click on the eye, or {key("H")} on the sub-session, shows or hides it. Your choice stays until you pick Automatic in the right-click menu. A hidden one that asks you still stands in the Inbox.',
                   window(left(0), right(0, 2, menu=True)))
            + step("With the keyboard", f'{key("→")} goes from a chat to its first sub-session at the right, {key("↓")} to the next, {key("←")} back to the chat. Enter, Ctrl+Enter, Ctrl+Shift+Enter, F8 and Ctrl+P work on sub-sessions as on chats.',
                   window(left(-1), right(0, 1)))
            + step("Folded to one line", "A click on the title folds the list, and it stays so. It takes at most 40% of the height and scrolls then. A chat with no sub-sessions has no such list.", window(left(4), right(4, fold=True))))
    box = ("<h3 style='margin-top:40px'>39b. Inbox</h3>" + step("One tab for Waits for you and News, Alt+2", "First the chats that ask you, then the new replies, then what is handled. The chat you pick shows at the right.", window(inbox(), right(1))))
    pro = ("<h3 style='margin-top:40px'>39c. Projects</h3>" + step("The Claude Projects (beta) have a tab, Alt+4", "It stands where News was, so Tasks keeps Alt+3. The tab shows only while the setting Claude Projects is on.", projects()))
    rules = ("<h3 style='margin-top:40px'>39d. The order of the list</h3><ul class='ibc'><li>Favorites on top, in your own order.</li><li>Then the groups you made or renamed, newest message on top inside each.</li><li>Then All chats, newest message on top. No Cold chats, no group New, no automatic folder groups.</li>"
             "<li>A chat moves up when you write to it, when its reply is finished and when it asks you, also when that happens in one of its sub-sessions. It does not move while it works.</li></ul>")
    return ('<section data-part="inbox-1230">' + CSS + "<h2>39. Inbox, a list like a messenger, sub-sessions at the right (decided 2026-12-30)</h2>"
            "<p class='ibc'>Chosen after a Q&amp;A with nine drawings. Each window is 810 px wide, like an upright one.</p>" + subs + box + pro + rules + "</section>")


if __name__ == "__main__":
    text = PAGE.read_text(encoding="utf8")
    text = re.sub(r'<section data-part="inbox-1230">.*?</section>', "", text, flags=re.S)
    rules = text.rfind("<section", 0, text.index("<h2>Rules"))
    PAGE.write_text(text[:rules] + build() + text[rules:], encoding="utf8", newline="\n")
