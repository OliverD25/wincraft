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
