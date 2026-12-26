"""Puts the Tasks page (stage D10) into Fleet.dc.html as section 28.

The drawing itself is design/fleet/task-walk/make.py; this only moves it into
the page, with its styles limited to the section. Run from the repo root,
after make_fleet_twopart.py:
python -I -X utf8 design/claude-design/make_fleet_tasks.py
"""
import re
import runpy
from pathlib import Path

HERE = Path(__file__).parent
PAGE = HERE / "Fleet.dc.html"
SCOPE = "[data-part=tasks]"


def scoped(css):
    """Each rule, valid only inside the section; the rule for body goes."""
    out = []
    for names, rules in re.findall(r"([^{}]+)\{([^{}]*)\}", css):
        names = [name.strip() for name in names.split(",")]
        if names in (["body"], ["h1"], ["h2"], ["p.n"]):
            continue
        parts = [f"{SCOPE} .t10" if n == ":root" else f"{SCOPE} .t10 {n}" for n in names]
        out.append(",".join(parts) + "{" + rules + "}")
    return "\n".join(out)


def files_part(bubble):
    """28g, drawn after the app's own test pictures; the file names are invented."""
    fill = "background:#141312;font:14px Consolas,monospace"
    link = lambda name: f'<span style="{fill};color:var(--ac);border-bottom:1px solid var(--ac);overflow-wrap:anywhere">{name}</span>'
    button = lambda word, key: f'<span class="bt s" style="margin-left:0">{word}{f" <i>{key}</i>" if key else ""}</span>'

    def box(text, opens, first=False):
        more = button("Open", "O" if first else "") if opens else ""
        return (f'<div class="code" style="align-items:flex-start"><span style="flex:1;min-width:0;overflow-wrap:anywhere;padding-top:2px">{text}</span>'
                f'<span style="display:flex;gap:6px;flex:none">{more}{button("Copy", "C" if first else "")}</span></div>')

    one, two = "clips/tests/first-round.mp4", "clips/tests/second-round.mp4"
    step = (f'<div class="st now"><span class="bx"></span><div style="flex:1;min-width:0">1. Play the two films one after the other. Files: {link(one)}, {link(two)}. '
            f'Then run <span style="{fill}">cargo test</span>.{box(one, True, True)}{box(two, True)}{box("cargo test", False)}'
            f'<div class="see"><b>You see:</b> the same film as in <span style="color:var(--ac);border-bottom:1px solid var(--ac)">the plan</span>.</div>'
            f'<div class="acts"><span class="bt p">Done <i>Space</i></span><span class="bt">Looks wrong <i>W</i></span></div></div>{bubble}</div>'
            f'<div class="st"><span class="bx"></span><span>2. Open {link("clips/tests/")} and count the files.</span></div>')
    card = lambda width: (f'<div class="w" style="width:{width}px;flex:none"><div class="b">'
                          f'<div style="font-size:18px;font-weight:600;margin-bottom:12px">2. Watch the two films</div>{step}</div></div>')
    return ('<h3 style="margin-top:34px">28g. Files in a step open with a click (built 2026-12-26, for the next Fleet version)</h3>'
            '<p>You asked for it with a picture. When a step names a file or a folder of the project, the name is a link: accent letters with a thin underline. '
            'Its box has the button "Open" left of "Copy". Each press of O opens the next file or link of the step, and a click on the name in the box opens it too. '
            'Other code, such as a command, looks as before and has only "Copy".</p>'
            f'<div class="t10"><div style="display:flex;gap:20px;align-items:flex-start">{card(760)}{card(420)}</div></div>')


def main():
    twopart = runpy.run_path(str(HERE / "make_fleet_twopart.py"), run_name="part")
    drawing = runpy.run_path(str(HERE.parent / "fleet" / "task-walk" / "make.py"), run_name="part")
    html = drawing["HTML"]
    body = html[html.index("<h2>"):]
    body = re.sub(r"<section id=\"\w+\"( class=\"g2\")?>", lambda m: f"<div{m[1] or ''}>", body).replace("</section>", "</div>")
    # The page has a class "mini" of its own.
    body = body.replace('class="pb mini"', 'class="pb mbar"')
    letters = iter("abcdefgh")
    body = re.sub(r"<h2>\w+\. (.*?)</h2>", lambda m: f'<h3 style="margin-top:34px">28{next(letters)}. {m[1]}</h3>', body)
    body = body.replace('<p class="n">', "<p>")
    body = body.replace('<div class="top">Fleet', '<div class="top" style="gap:6px;color:#f3f2f2;font-weight:600">' + twopart["FLEET_ICON"] + "Fleet")
    # The drawings are made for the dark theme; the text around them keeps the page's own look.
    body = re.sub(r'(<div(?: class="g2")?>)(?=<div class="w">)',
                  lambda m: '<div class="t10">' + m[1], body)
    parts = re.split(r'(?=<h3 )', body)
    body = "".join(p + "</div>" if 'class="t10"' in p else p for p in parts)
    bubble = ('<span class="ib" title="Copy this step and open the chat for a remark (R)" style="flex:none;width:22px;height:22px;border:0;background:none;display:inline-flex;align-items:center;justify-content:center;color:#bab6b6">'
              '<svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4">'
              '<path d="M2.5 3h11v8H8l-3 2.6V11H2.5z"/><path d="M5.4 7h.01M8 7h.01M10.6 7h.01" stroke-width="1.8" stroke-linecap="round"/></svg></span>')
    line = 'weather-api, task 2 "Test the forecast on the phone", step 5 "Search for this town and tap the first result": '
    body += ('<h3 style="margin-top:34px">28f. A remark about a task or a step (built in Fleet 0.9.0) <span class="rec">your picks</span></h3>'
             '<p>Asked on 2026-12-23. "Looks wrong" is for a step that failed; this is for any other thought. '
             'One click on the icon, or R, copies a short line that names the step, and opens the project\'s chat. '
             'There you press Ctrl+V and type your remark. Fleet sends nothing.</p>'
             '<div class="t10"><div class="g2"><div class="w"><div class="b">'
             f'<div style="display:flex;align-items:center;font-size:18px;font-weight:600">2. Test the forecast on the phone<span style="margin-left:auto"></span>{bubble}</div>'
             '<div class="st now" style="margin-top:12px"><span class="bx"></span><div style="flex:1">5. Search for this town and tap the first result.'
             '<div class="see"><b>You see:</b> the forecast of Kyiv, with seven days.</div>'
             '<div class="acts"><span class="bt p">Done <i>Space</i></span><span class="bt">Looks wrong <i>W</i></span></div></div>' + bubble + '</div>'
             '<div class="st"><span class="bx"></span><span>6. Turn the phone to the side.<div class="see">You see: the week as a chart.</div></span></div>'
             '<div class="sm" style="margin:8px 12px 0">Other steps and the tasks in the list show the icon only under the mouse or while they are selected. A time at the right stays where it is; the icon stands left of it.</div></div></div>'
             '<div class="w"><div class="b"><div class="hd">In the chat, after Ctrl+V</div>'
             f'<div class="f" style="margin-top:12px;border-color:var(--line)">{line}<span class="car"></span></div>'
             '<div class="sm" style="margin-top:10px">For a whole task the line ends after its title. It has no line break, so a paste sends nothing.</div></div></div></div></div>')
    body += files_part(bubble)
    section = ('<section data-part="tasks"><h2>28. The Tasks page: work through your tasks (built in Fleet 0.7.1 and WinCraft 0.33.0)</h2>'
               "<p>Asked on 2026-12-22, after you lost your step while you worked through a task in VS Code. "
               "The right part has a second page, Tasks, next to Stats. The tasks here are invented.</p>" + body + "</section>")
    page = PAGE.read_text(encoding="utf8")
    page = re.sub(r'<section data-part="tasks">.*?</section>', "", page, flags=re.S)
    page = re.sub(r"/\*tasks\*/.*?/\*end tasks\*/", "", page, flags=re.S)
    page = page.replace("</style>", "/*tasks*/" + scoped(drawing["CSS"].replace(".mini{", ".mbar{"))
                        + f"\n{SCOPE} .t10{{color:#f3f2f2;font:14px/20px \"Segoe UI Variable Text\",\"Segoe UI\",sans-serif;width:1463px}}/*end tasks*/</style>", 1)
    rules = page.rfind("<section", 0, page.index("<h2>Rules"))
    PAGE.write_text(page[:rules] + section + page[rules:], encoding="utf8", newline="\n")


if __name__ == "__main__":
    main()
