"""Writes section 30 (Claude Projects in the list, a small beta) into "Fleet.dc.html".

Run from the repo root, after make_fleet_twopart.py, make_fleet_tasks.py and make_fleet_090.py:
python -I -X utf8 design/claude-design/make_fleet_projects.py
Safe to run twice: it replaces its own section."""
import re
import runpy
from pathlib import Path

HERE = Path(__file__).parent
PAGE = HERE / "Fleet.dc.html"
two = runpy.run_path(str(HERE / "make_fleet_twopart.py"), run_name="part")
nine = runpy.run_path(str(HERE / "make_fleet_090.py"), run_name="part")
ASK, WORK, IDLE, FOLD = two["ASK"], two["WORK"], two["IDLE"], two["FOLD"]
header, group, TABS, cap, switch = two["header"], two["group"], two["TABS"], nine["cap"], nine["switch"]

CSS = """
.pjb{flex:none;padding:0 6px;border:1px solid var(--border);border-radius:8px;font-size:12px;line-height:14px;font-weight:400;color:var(--text2)}
.pjr{padding:4px 24px 24px;max-width:640px}
.pjr .pjs{font-size:14px;font-weight:600;margin:12px 0 4px}
.pjr .big{color:var(--text);font-size:18px;line-height:26px;margin:0 0 12px}
.pjr .p2r{margin-bottom:2px}
"""


def cube(size=16, look=""):
    """A project's icon: a box. Every status mark is round, so the shape alone tells a project."""
    return (f'<svg width="{size}" height="{size}" viewBox="0 0 16 16" style="flex:none;{look}" aria-hidden="true">'
            '<path d="M8 1.4 14 4.7v6.6L8 14.6 2 11.3V4.7zM2 4.7l6 3.3 6-3.3M8 8v6.6" fill="none" stroke="currentColor" '
            'stroke-width="1.3" stroke-linejoin="round"/></svg>')


BETA = '<span class="pjb">beta</span>'


def project(mark, name, age, picked=False):
    return (f'<div class="row two{" selrow" if picked else ""}"><span style="width:10px;flex:none"></span>{mark}{cube()}'
            f'<div class="body"><div class="l1"><span class="nm">{name}</span>{BETA}</div>'
            f'<div class="t2">as of {age} ago</div></div></div>')


def thread(mark, name, time, text, picked=False):
    return (f'<div class="row two{" selrow" if picked else ""}"><span style="width:34px;flex:none"></span>{mark}'
            f'<div class="body"><div class="l1"><span class="nm">{name}</span><span class="tm">{time}</span></div>'
            f'<div class="t2">{text}</div></div></div>')


def says(text):
    return (f'<div class="row two" style="align-items:center"><span style="width:10px;flex:none"></span>'
            f'{cube(look="color:var(--text2)")}<div class="body"><div class="t2" style="margin:0;font-size:13px;white-space:normal">{text}</div></div></div>')


def projects(pick="", line=True):
    return (group("Claude Projects", 2, line)
            + project(WORK, "Garden shop website", "8 minutes", pick == "project")
            + thread(ASK, "Choose the photo style", "21 min", "Needs your answer", pick == "thread")
            + thread(WORK, "Write the plant pages", "9 min", "Working")
            + project(IDLE, "Bakery newsletter", "26 minutes"))


def right(kind):
    if kind == "thread":
        top, mark, extra = "Choose the photo style", ASK, ""
        body = ('<div class="pjs" style="color:var(--warn)">Asks you · 21 min</div>'
                '<p class="big">It waits for your answer. The question is in the Claude app.</p>')
        facts = '<div class="p2r"><span>Project</span><span>Garden shop website</span></div>'
        button = "Open the thread in the Claude app"
    else:
        top, mark, extra = "Garden shop website", WORK, cube(20)
        body = '<div class="pjs" style="color:var(--info)">Working</div>'
        facts = '<div class="p2r"><span>Threads</span><span>1 asks you, 1 works</span></div>'
        button = "Open the project in the Claude app"
    return (f'<div class="p2h">{mark}{extra}<span class="t">{top}</span>{BETA}</div><div class="pjr">{body}{facts}'
            '<div class="p2r"><span>State</span><span style="color:var(--text2)">as of 8 minutes ago</span></div>'
            f'<span class="nbtn" style="display:inline-block;height:26px;line-height:26px;margin-top:14px">{button}<span class="p2k">Enter</span></span></div>')


def window(theme, pick):
    chats = two["long_listing"]().replace(" selrow", "")[:-6] + projects(pick) + "</div>"
    width, height = two["TALL"]
    return (f'<div class="{theme} deck w2" style="width:{width}px;min-height:{height}px;border-radius:8px">'
            f'{header(False, True, words=True)}<div class="parts"><div class="lp">{TABS}{chats}</div>'
            f'<div class="split"></div><div class="rp">{right(pick)}</div></div></div>')


def small(theme, rows):
    return f'<div class="{theme} deck" style="width:360px"><div class="list">{rows}</div></div>'


def folded(theme):
    head = (group("Claude Projects", "2 projects").replace(FOLD, FOLD.replace('style="flex:none"', 'style="flex:none;transform:rotate(-90deg)"'))
            .replace('<span class="gc">', f'<span style="margin-left:auto;display:inline-flex">{ASK}</span><span class="gc" style="margin-left:0">'))
    return (f'<div class="{theme} deck" style="width:360px;padding-bottom:12px"><div class="list">{head}</div>'
            '<div class="menu" style="width:240px;margin:8px 0 0 60px"><div class="mi"><span>Open in the Claude app</span><span class="mk2">Enter</span></div>'
            '<div class="mi"><span>Copy the name</span><span class="mk2">Ctrl+C</span></div></div></div>')


def settings(theme):
    line = lambda name, more, end: (f'<div class="n9r"><span>{name}{f"<small>{more}</small>" if more else ""}</span>{end}</div>')
    return (f'<div class="{theme} deck n9set" style="width:620px"><h4>Chats</h4><div class="n9hd">Claude Code</div>'
            + line("Claude Projects (beta)", "Lists the Claude app's projects and their active threads. Fleet only reads them.", switch(False))
            + line("Claude Code hook", "", '<span class="sbtn">Connect to Claude Code</span>')
            + "</div>")


def pair(name, draw):
    return '<div class="side">' + cap(name, draw("dark")) + cap("The same, light", draw("light")) + "</div>"


SECTION = (
    '<section data-part="projects"><h2>30. Claude Projects in the list: a small beta (built, Fleet 0.12.0)</h2>'
    '<p>You approved it on 2026-12-23. The projects here are invented. Nothing pops up and nothing makes a sound for a project.</p>'
    '<h3 style="margin-top:26px">30a. A thread is chosen</h3>'
    '<p>The projects stand in a group of their own, at the end of the list. A box before the name says "this is a project"; every status mark is round. '
    'Under a project stand only the threads that work or wait for you. A click or Enter opens the project or the thread in the Claude app. '
    'Threads do not count in the header or on "Waits for you" in the beta, because their state can be some minutes old.</p>'
    + window("dark", "thread")
    + '<h3 style="margin-top:34px">30b. A project is chosen</h3>'
    '<p>The right part has the name, the state, its age and one button. The age is grey: the Claude app writes seldom while a project is quiet, so an old time is no fault.</p>'
    + window("light", "project")
    + '<h3 style="margin-top:34px">30c. The rows, close up</h3>'
    '<p>The first project has two active threads. The second has none, so its row stands alone. '
    'Folded, the group says "2 projects" with the most urgent mark. A right-click on a row has "Open in the Claude app" and "Copy the name".</p>'
    + pair("Two projects", lambda t: small(t, projects("", False)))
    + '<div style="height:16px"></div>' + pair("Folded, and the right-click menu of a row", folded)
    + '<h3 style="margin-top:34px">30d. When there is nothing to show</h3>'
    '<p>One quiet row takes the place of all projects. The other chats work as before.</p>'
    + pair("Fleet cannot read the projects", lambda t: small(t, group("Claude Projects", 0).replace('<span class="gc">0</span>', BETA)
                                                             + says("Fleet cannot read Claude Projects now")))
    + '<div style="height:16px"></div>'
    + pair("No project was opened on this PC yet", lambda t: small(t, group("Claude Projects", 0).replace('<span class="gc">0</span>', BETA)
                                                                   + says("No projects yet. Open one in the Claude app.")))
    + '<h3 style="margin-top:34px">30e. The switch</h3>'
    '<p>In Fleet\'s settings, on the page Chats, under Claude Code, above the row of the hook. It is off at first. While it is off, Fleet reads nothing of the projects and the group is not there.</p>'
    + pair("Fleet settings, Chats", settings) + '</section>')

if __name__ == "__main__":
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="projects">.*?</section>', "", page, flags=re.S)
    page = re.sub(r"/\*projects\*/.*?/\*end projects\*/", "", page, flags=re.S)
    page = page.replace("</style>", "/*projects*/" + CSS + "/*end projects*/</style>", 1)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    PAGE.write_text(page[:rules] + SECTION + page[rules:], encoding="utf8", newline="\n")
