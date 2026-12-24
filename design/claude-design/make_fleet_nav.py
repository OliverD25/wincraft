"""Gives "Fleet.dc.html" a contents page: one section is shown at a time, with a bar to go on.

Run last, after every other make_fleet_*.py script:
python -I -X utf8 design/claude-design/make_fleet_nav.py
Safe to run twice. It works without the script part too; the script only scrolls."""
import html
import re
from pathlib import Path

PAGE = Path(__file__).parent / "Fleet.dc.html"
PARTS = [("The list of chats", [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 17, 18, 19, 21, 22, 23, 31, 32]),
         ("Tabs, pages and the right part", [11, 13, 14, 16, 24, 27, 28, 33, 34, 35, 36]),
         ("The app, its icon and notices", [12, 20, 25, 26, 29, 30])]
CSS = """
main{padding:12px 12px 40px}
.nvi{position:fixed;top:0;left:0;width:1px;height:1px;opacity:0;pointer-events:none}
main>section{display:none;border-top:0;padding-top:8px}
main:not(:has(#nv0:checked)):not(:has(#nvall:checked))>header{display:none}
.nvc,.nvb{display:none}
main:has(#nv0:checked) .nvc{display:block}
.nvb{position:sticky;top:0;z-index:90;background:#141312;border-bottom:1px solid #444141;padding:8px 0;font-size:14px}
.nvl{display:flex;align-items:center;gap:8px}
.nvl label,.nvh button{cursor:pointer;height:32px;display:inline-flex;align-items:center;padding:0 12px;border:1px solid #444141;border-radius:6px;background:#1c1a19;color:#f3f2f2;white-space:nowrap}
.nvl label:hover,.nvc label:hover,.nvh button:hover{background:#2d2b2b}
.nvl b{flex:1;min-width:0;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;padding:0 8px}
.nvh{display:flex;gap:6px;flex-wrap:wrap;margin-top:8px}
.nvh button{height:26px;padding:0 10px;font:13px 'Segoe UI',system-ui,sans-serif;color:#bab6b6}
.nvc h3{margin:26px 0 8px;font-size:15px;color:#bab6b6}
.nvg{display:grid;grid-template-columns:repeat(auto-fill,minmax(400px,1fr));gap:8px}
.nvg label{cursor:pointer;display:flex;gap:12px;min-height:52px;align-items:center;padding:8px 14px;border:1px solid #2d2b2b;border-radius:8px;background:#1c1a19;font-size:14px;line-height:19px}
.nvg label i{font-style:normal;color:#bab6b6;min-width:20px;text-align:right}
.nvg small{display:block;font-size:12px;color:#bab6b6}
.nvg.new label{border-color:#e1ad66}
main:has(.nvi:focus-visible) .nvl b{outline:1px solid #e1ad66;border-radius:4px}
"""
JS = """<script>(()=>{const m=document.querySelector('main');
m.addEventListener('change',e=>{if(e.target.name==='nv')scrollTo(0,0)});
m.addEventListener('click',e=>{const b=e.target.closest('.nvh button');if(!b)return;
const h=document.querySelectorAll('main>section')[b.dataset.s-1].querySelectorAll('h3')[b.dataset.h];
scrollTo(0,h.getBoundingClientRect().top+scrollY-b.closest('.nvb').offsetHeight-12)})})()</script>"""


def build(page):
    page = re.sub(r"<!--nav-->.*?<!--end nav-->", "", page, flags=re.S)
    page = re.sub(r"/\*nav\*/.*?/\*end nav\*/", "", page, flags=re.S)
    plain = lambda text: html.unescape(re.sub(r"<[^>]+>", "", text)).strip()
    items = []
    for body in re.findall(r"<section\b.*?</section>", page, flags=re.S):
        full = plain(re.search(r"<h2[^>]*>(.*?)</h2>", body, re.S)[1])
        m = re.match(r"(?:(\d+)\. )?(.*?)(?: \(([^()]*)\))?$", full)
        items.append((int(m[1] or 0), m[2], m[3] or "", [plain(h) for h in re.findall(r"<h3[^>]*>(.*?)</h3>", body, re.S)]))
    esc = html.escape

    def card(at):
        number, name, note, _ = items[at]
        return (f'<label for="nv{at + 1}"><i>{number or ""}</i><span>{esc(name)}{f"<small>{esc(note)}</small>" if note else ""}</span></label>')

    def grid(name, chosen, new=False):
        return f'<h3>{name}</h3><div class="nvg{" new" if new else ""}">' + "".join(map(card, chosen)) + "</div>" if chosen else ""

    pick = [i for i, it in enumerate(items) if "for your pick" in it[2]]
    used, parts = set(pick), grid("New: ideas that wait for your pick", pick, True)
    known = {n for _, numbers in PARTS for n in numbers}
    parts += grid("Newest", [i for i, it in enumerate(items) if it[0] and it[0] not in known and i not in used])
    for name, numbers in PARTS:
        parts += grid(name, [i for i, it in enumerate(items) if it[0] in numbers and i not in used])
    parts += grid("Rules", [i for i, it in enumerate(items) if not it[0]])
    parts += '<h3>Everything on one long page</h3><div class="nvg"><label for="nvall"><i></i><span>Show all sections<small>As before, for a search with Ctrl+F</small></span></label></div>'

    title = lambda i: f"{items[i][0]}. {items[i][1]}" if items[i][0] else items[i][1]
    bars, css, inputs = "", CSS, '<input class="nvi" type="radio" name="nv" id="nv0" aria-label="Contents" checked>'
    for i, (_, _, _, heads) in enumerate(items):
        k = i + 1
        back = f'<label for="nv{k - 1}">‹ Back</label>' if i else ""
        on = f'<label for="nv{k + 1}">Next ›</label>' if k < len(items) else ""
        short = lambda t: t if len(t) <= 44 else t[:42].rstrip() + "…"
        links = "".join(f'<button data-s="{k}" data-h="{h}">{esc(short(t))}</button>' for h, t in enumerate(heads)) if len(heads) > 1 else ""
        bars += (f'<div class="nvb nvb{k}"><div class="nvl"><label for="nv0">☰ Contents</label><b>{esc(title(i))}</b>{back}{on}</div>'
                 + (f'<div class="nvh">{links}</div>' if links else "") + "</div>")
        inputs += f'<input class="nvi" type="radio" name="nv" id="nv{k}" aria-label="{esc(title(i))}">'
        css += f"main:has(#nv{k}:checked)>section:nth-of-type({k}),main:has(#nv{k}:checked) .nvb{k}{{display:block}}\n"
    inputs += '<input class="nvi" type="radio" name="nv" id="nvall" aria-label="All sections">'
    bars += '<div class="nvb nvba"><div class="nvl"><label for="nv0">☰ Contents</label><b>All sections</b></div></div>'
    css += "main:has(#nvall:checked)>section,main:has(#nvall:checked) .nvba{display:block}\n"
    page = page.replace("</style>", "/*nav*/" + css + "/*end nav*/</style>", 1)
    page = page.replace("<main>", f"<main><!--nav-->{inputs}{bars}<!--end nav-->", 1)
    page = page.replace("</header>", f'</header><!--nav--><div class="nvc">{parts}</div><!--end nav-->', 1)
    return page.replace("</main>", f"</main><!--nav-->{JS}<!--end nav-->", 1)


if __name__ == "__main__":
    PAGE.write_text(build(PAGE.read_text(encoding="utf8")), encoding="utf8", newline="\n")
