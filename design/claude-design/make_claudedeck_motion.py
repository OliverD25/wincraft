"""Add section 22, status marks that move, to ClaudeDeck.dc.html.

Usage: python -I make_claudedeck_motion.py <in.html> <out.html>
Input is the v80 page. The section goes in before the "Rules" section.
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
page = open(src, encoding="utf-8").read()
assert "22. Status marks that move" not in page, "section 22 is already in the page"


def mark(needle):
    m = re.search(r'<svg class="mk"(?:(?!</svg>).)*' + re.escape(needle) + r'(?:(?!</svg>).)*</svg>', page)
    assert m, needle
    return m.group(0)


MK = {
    "working": mark('stroke="var(--info)" stroke-opacity=".3"'),
    "background": mark('stroke-dasharray="2.2 1.6"/><circle cx="7" cy="7" r="2"'),
    "asks": mark("M7 1.5a5.3"),
    "approval": mark('M7 1.2 13 12.3H1z'),
    "done": mark('fill="var(--ok)"/><path d="M4 7.2'),
    "idle": mark('r="4.6" fill="none" stroke="var(--text2)"'),
    "stopped": mark('rx="1.5" fill="var(--dis)"'),
    "waits": mark('<rect x="1.8" y="1.8" width="10.4" height="4.4"'),
}

# Live motion. "steps(n)" plays it at the frame rate the app would paint:
# 20 steps over 2 s is 10 frames a second.
CSS = """
.mv{display:inline-flex;flex:none;position:relative;width:14px;height:14px}
.mv>svg{display:block}
@keyframes mvturn{to{transform:rotate(360deg)}}
@keyframes mvbreathe{0%,100%{transform:scale(1);opacity:1}50%{transform:scale(1.15);opacity:.6}}
@keyframes mvfade{0%,100%{opacity:1}50%{opacity:.4}}
@keyframes mvhalo{0%{transform:scale(.7);opacity:.7}100%{transform:scale(1.9);opacity:0}}
.mv.turn>svg{animation:mvturn 2s linear infinite}
.mv.turn.f10>svg{animation-timing-function:steps(20)}
.mv.turn.f20>svg{animation-timing-function:steps(40)}
.mv.slow>svg{animation:mvturn 4s linear infinite}
.mv.slow.f10>svg{animation-timing-function:steps(40)}
.mv.slow.f20>svg{animation-timing-function:steps(80)}
.mv.breathe>svg{animation:mvbreathe 1.2s cubic-bezier(.37,0,.63,1) infinite}
.mv.breathe.f10>svg{animation-timing-function:steps(6)}
.mv.breathe.f20>svg{animation-timing-function:steps(12)}
.mv.fade>svg{animation:mvfade 1.2s ease-in-out infinite}
.mv.fade.f10>svg{animation-timing-function:steps(6)}
.mv.halo::after{content:"";position:absolute;inset:0;border-radius:50%;border:1.5px solid var(--warn);animation:mvhalo 1.4s ease-out infinite}
.mv.halo.f10::after{animation-timing-function:steps(7)}
.mlab{border-collapse:collapse;font-size:13px;color:var(--text);background:var(--win);border:1px solid var(--border);border-radius:8px}
.mlab td,.mlab th{padding:9px 14px;text-align:left;border-bottom:1px solid var(--raised)}
.mlab th{font-size:12px;font-weight:600;color:var(--text2)}
.mlab td.c{text-align:center}
.mlab tr:last-child td{border-bottom:0}
.mlab .big .mv{transform:scale(2);margin:6px}
"""
page = page.replace("</style>", CSS + "</style>", 1)


def mv(kind, how, f10=False):
    cls = "mv" + (f" {how}" if how else "") + (f" {f10}" if isinstance(f10, str) else " f10" if f10 else "")
    return f'<span class="{cls}">{MK[kind]}</span>'


PULSES = {"A": "breathe", "B": "halo", "C": "fade"}


def lab(theme):
    head = ('<tr><th>Mark</th><th>Today (Windows effects on)</th><th>Option A: breathe</th><th>Option B: halo</th>'
            '<th>Option C: fade</th></tr>')
    rows = [
        ("Working", "working", "turn", None),
        ("Background", "background", "slow", None),
        ("Asks you", "asks", None, "pulse"),
        ("Needs approval", "approval", None, "pulse"),
    ]
    out = []
    for name, kind, turn, pulse in rows:
        today = mv(kind, "turn" if kind == "working" else "")
        cells = []
        for opt in "ABC":
            how = turn or PULSES[opt]
            cells.append(f'<td class="c big">{mv(kind, how)}</td>')
        out.append(f'<tr><td>{name}</td><td class="c big">{today}</td>{"".join(cells)}</tr>')
    still = "".join(MK[k] for k in ("done", "idle", "stopped", "waits"))
    out.append(f'<tr><td>Done, Idle, Stopped, Waits on a server</td><td class="c" colspan="4" '
               f'style="letter-spacing:8px">{still} <span style="letter-spacing:0;color:var(--text2)">stay still '
               'in every option</span></td></tr>')
    return f'<table class="{theme} mlab">{head}{"".join(out)}</table>'


def rate(theme):
    def r(label, f10):
        return (f'<tr><td>{label}</td>'
                f'<td class="c big">{mv("working", "turn", f10)}</td>'
                f'<td class="c big">{mv("background", "slow", f10)}</td>'
                f'<td class="c big">{mv("asks", "breathe", f10)}</td>'
                f'<td class="c big">{mv("approval", "breathe", f10)}</td></tr>')
    return (f'<table class="{theme} mlab"><tr><th>Frames a second</th><th>Working</th><th>Background</th>'
            f'<th>Asks you (A)</th><th>Needs approval (A)</th></tr>'
            + r("10 (today's ring)", True) + r("20 (picked)", "f20") + r("Smooth (about 30)", False) + "</table>")


def chev():
    return ('<svg width="12" height="12" viewBox="0 0 10 10" style="flex:none" aria-hidden="true">'
            '<path d="M2 3.5l3 3 3-3" fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg>')


ROWS = [
    ("working", "turn", "F1os Fable Session", "f1-code-review", "3 min", "Running a command"),
    ("asks", "breathe", "WinCraft design", "design", "1 min", "Which pulse should the marks use?"),
    ("approval", "breathe", "VerdictAI - UA Legal AI platform", "main", "20 s", "Waits for your OK to run a command"),
    ("background", "slow", "NewsroomCMS", "folder-move", "12 min", "Last: the build runs in the background"),
    ("done", "", "F1OS design", "vibrant-gates", "1 h", "Last: I fixed the task list in docs/my-tasks.md"),
    ("idle", "", "AgentSKU design", "main", "5 h", "Last: the product photos need no new work"),
]


def deck(theme, width=380):
    rows = []
    for kind, how, name, branch, tm, last in ROWS:
        rows.append(f'<div class="row two"><span style="width:10px;flex:none"></span>{mv(kind, how)}'
                    f'<div class="body" style="min-width:0;flex:1"><div class="l1"><span class="nm">{name}</span>'
                    f'<span class="tag">{branch}</span><span class="tm">{tm}</span></div>'
                    f'<div class="t2">{last}</div></div></div>')
    return (f'<div class="{theme} deck" style="width:{width}px"><div class="tabs"><span class="tab on">Chats</span>'
            f'<span class="tab">News</span><span class="tab">Servers</span><span class="tab">Stats</span></div>'
            f'<div class="list"><div class="gh2">{chev()}<span>Projects</span><span class="gc">{len(ROWS)}</span>'
            f'</div>{"".join(rows)}</div></div>')


DD = ('<span style="display:inline-flex;align-items:center;gap:8px;padding:3px 10px;border:1px solid var(--border);'
      'border-radius:5px;background:var(--raised);font-size:13px;white-space:nowrap;flex:none;margin-left:12px">{}<svg width="10" height="10" viewBox="0 0 10 10">'
      '<path d="M2 3.5l3 3 3-3" fill="none" stroke="var(--text2)" stroke-width="1.4"/></svg></span>')


def settings(theme):
    help_ = ('<br><span style="font-size:12px;color:var(--text2)">The marks of chats that work or wait for you move. '
             'Follow Windows: only when Windows animation effects are on.</span>')
    return (f'<div class="{theme} settings" style="width:480px"><div class="shead">View</div>'
            f'<div class="srow"><span>Status mark</span>{DD.format("Shapes")}</div>'
            f'<div class="srow" style="align-items:flex-start"><span>Animate status marks{help_}</span>'
            f'{DD.format("Follow Windows")}</div>'
            f'<div class="srow"><span>A line of text (the question, or what it does)</span>'
            '<span class="sw on"><span></span></span></div></div>')


def dmenu(theme):
    def mi(t, on=False):
        tick = "✓" if on else ""
        return f'<div class="mi"><span>{t}</span><span class="mk2">{tick}</span></div>'
    return (f'<div class="{theme} menu" style="width:190px">' + mi("Follow Windows", True) + mi("Always")
            + mi("Never") + "</div>")


def cap(text):
    return f'<div class="cap">{text}</div>'


REC = '<span class="rec">Recommended</span>'

section = (
    '<section><h2>22. Status marks that move (approved 2026-12-14: Option A)</h2>'
    "<p>Asked on 2026-12-14: the marks of chats that are busy or wait for your reply should move, so a chat that is "
    "not idle catches the eye. Today only <b>Working</b> (a turning ring, one turn in 2 seconds) and a busy job on a "
    "server (a slow pulse) move, and only while the Windows switch <b>Animation effects</b> is on. On your PC it is "
    "off, so every mark stands still.</p>"
    "<p>Decided in the coding session's Q&amp;A (2026-12-14): a new setting <b>Animate status marks</b> with "
    "<b>Follow Windows</b> (the default), <b>Always</b> and <b>Never</b>. <b>Working</b> keeps its ring, "
    "<b>Background</b> gets a slow turn, <b>Asks you</b> and <b>Needs approval</b> get a pulse. "
    "<b>Waits on a server</b>, <b>Done</b>, <b>Idle</b>, <b>Stopped</b>, <b>Failed</b> and cold marks stay still.</p>"
    "<p>All marks on this page move for real. In the tables they are drawn twice as big, so the motion is easy to "
    "see; in the list they have their real 14 px size.</p>"

    '<h3 style="margin-top:24px">The pulse: three options</h3><ul>'
    f"<li><b>Option A, breathe</b> <span class=\"rec\">Picked 2026-12-14</span>: the mark grows to 115% and fades to 60%, then back, once every 1.2 s, "
    "soft at both ends (a cosine curve, exact at 0, 0.6 s and 1.2 s). It is clearly alive, but it stays inside its own place on the row.</li>"
    "<li><b>Option B, halo</b>: the mark stays still; a thin amber ring grows out of it and fades, once every "
    "1.4 s. The strongest call for attention, but the ring reaches into the space around the mark.</li>"
    "<li><b>Option C, fade</b>: the mark only fades to 40% and back, once every 1.2 s, no size change. The calmest; "
    "on a busy list it is easy to miss.</li>"
    "<li><b>Background</b> turns once every 4 s, half the speed of <b>Working</b>, so the two stay easy to tell "
    "apart. It is the same in every option.</li></ul>"
    '<div class="side">'
    f'<div>{cap("Dark")}{lab("dark")}</div>'
    f'<div>{cap("Light")}{lab("light")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">How smooth</h3>'
    "<p>Today the ring is drawn 10 times a second. That keeps WinCraft light (Principle 5), and a turning ring looks "
    "fine at that rate. A pulse at 10 frames a second looks a little stepped. <b>Picked: 20 frames a second</b>, for every moving mark, only while one is in view. Below, the three rates side by side.</p>"
    '<div class="side">'
    f'<div>{cap("Dark, Option A")}{rate("dark")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">The list with Option A</h3>'
    '<div class="side">'
    f'<div>{cap("Dark")}{deck("dark")}</div>'
    f'<div>{cap("Light")}{deck("light")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">The setting</h3>'
    "<p>Under <b>View</b>, right after <b>Status mark</b>: the dropdown <b>Animate status marks</b>. The row is never greyed: while <b>Status mark</b> is <b>Off</b>, it changes nothing.</p>"
    '<div class="side">'
    f'<div>{cap("Settings → ClaudeDeck → View")}{settings("dark")}</div>'
    f'<div>{cap("The dropdown open")}{dmenu("dark")}</div>'
    f'<div>{cap("Light")}{settings("light")}</div>'
    "</div>"

    '<h3 style="margin-top:24px">Light on the PC (Principle 5)</h3><ul>'
    "<li>ClaudeDeck paints a new frame for the motion only while a moving mark is in view and the window is shown. "
    "Hidden in the tray, minimized, or with every moving chat folded or scrolled away, it paints nothing extra.</li>"
    "<li>A folded group or folded forks show the most urgent mark of their chats; that mark moves too.</li>"
    "<li><b>Never</b> (and <b>Follow Windows</b> with Windows animation effects off) draws every mark still, as "
    "today.</li>"
    "<li><b>Mini mode</b> moves its marks the same way. The chat notice card (section 20), the tray badge and the "
    "header counts stay still; the header's <b>Working</b> ring stands still too (it used to turn with Windows "
    "animation effects on).</li>"
    "<li>The mark in the hover panel moves like the row's mark.</li>"
    "<li>The pulse of a busy job on a server follows the setting too: <b>Always</b> makes it pulse, <b>Never</b> "
    "keeps it still.</li></ul>"
    "<p>Decided on 2026-12-14 in a Q&amp;A: Option A (breathe), 20 frames a second, mini mode moves too, and the "
    "setting under <b>View</b> right after <b>Status mark</b>, as drawn. Approved on 2026-12-14: \"Approved, build it\".</p>"
    "</section>"
)

anchor = "<section><h2>Rules</h2>"
assert page.count(anchor) == 1
page = page.replace(anchor, section + anchor, 1)
open(dst, "w", encoding="utf-8", newline="").write(page)
print("ok", len(page.encode("utf-8")))
