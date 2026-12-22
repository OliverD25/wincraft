"""Draws the design of Fleet's Tasks page (stage D10) into design/fleet/task-walk/index.html.
Run from the repo root: python -I -X utf8 design/fleet/task-walk/make.py . Invented tasks only."""
from pathlib import Path

CSS = """
*{box-sizing:border-box}body{margin:0;padding:28px;background:#0f0e0e;color:#f3f2f2;font:14px/20px "Segoe UI Variable Text","Segoe UI",sans-serif;width:1500px}
:root{--bg:#1c1a19;--panel:#262322;--line:#444141;--t2:#bab6b6;--t3:#7d7979;--ac:#e1ad66;--ok:#8fbf7f;--warn:#e88a4a;--info:#8fb0d0}
h1{font-size:20px;margin:0 0 4px}h2{font-size:15px;margin:30px 0 10px;font-weight:600}p.n{margin:0 0 8px;color:var(--t2);font-size:13px;max-width:1100px}
.w{background:var(--bg);border:1px solid var(--line);border-radius:8px;overflow:hidden}
.top{height:28px;background:var(--panel);border-bottom:1px solid var(--line);display:flex;align-items:center;padding:0 12px;font-size:12px;color:var(--t2);gap:14px}.top b{margin-left:auto;font-weight:400;letter-spacing:9px}
.parts{display:flex}.lp{width:360px;flex:none;border-right:1px solid var(--line)}.rp{flex:1;min-width:0}
.tabs{display:flex;gap:16px;padding:7px 14px 0;border-bottom:1px solid var(--line);font-size:13px;color:var(--t2)}.tabs span{padding-bottom:6px}.tabs .on{color:#f3f2f2;font-weight:600;border-bottom:2px solid var(--ac)}
.pill{background:var(--info);color:#1c1a19;border-radius:9px;padding:0 6px;font-size:12px;margin-left:4px;font-weight:600}
.lr{padding:6px 14px;font-size:13px;display:flex;gap:8px;align-items:center}.lr .k{margin-left:auto;color:var(--t2);font-size:12px;white-space:nowrap}.lr.g{font-weight:600}.lr.i{padding-left:34px;color:var(--ac)}.lr.w0{color:var(--t2)}.lr.sel{background:#e1ad662e;outline:1px solid var(--ac);outline-offset:-1px}
.ch{display:flex;gap:8px;padding:5px 14px 6px 22px;font-size:13px;line-height:18px}.ch>div{flex:1;min-width:0}.ch .mk{width:16px;flex:none;display:flex;justify-content:center;padding-top:5px}.ch .mk b{margin-top:-5px}.c1{display:flex}.c1 .k{margin-left:auto;color:var(--t2);font-size:12px}.c2{font-size:12px;color:var(--t2)}.ch.sel{background:#e1ad662e;outline:1px solid var(--ac);outline-offset:-1px}
.h{padding:12px 20px 4px;font-size:18px;font-weight:600}
.b{padding:16px 24px 24px;max-width:860px}
.cap{display:flex;align-items:center;gap:8px;font-size:12px;color:var(--t2);white-space:nowrap}.hd{display:flex;align-items:center;font-weight:600;font-size:13px;gap:12px}.hd .cap{margin-left:auto;font-weight:400}
.ib{width:22px;height:22px;border-radius:4px;display:inline-flex;align-items:center;justify-content:center;color:#f3f2f2;border:1px solid var(--line)}
.bt{height:26px;border:1px solid var(--line);border-radius:4px;padding:0 12px;display:inline-flex;align-items:center;gap:8px;font-size:13px;white-space:nowrap}.bt i{font-style:normal;font-size:12px;opacity:.75}.bt.p{background:var(--ac);color:#1c1a19;border-color:var(--ac);font-weight:600}.bt.p i{font-weight:400}.bt.o{border-color:var(--warn);color:var(--warn)}.bt.s{height:22px;font-size:12px;padding:0 8px}
.go{margin:14px 0 10px;border:1px solid var(--ac);border-radius:6px;background:#e1ad661a;padding:10px 14px;display:flex;align-items:center;gap:12px}.go small{display:block;color:var(--t2);font-size:12px;line-height:17px}.go .bt{margin-left:auto}
.r{display:flex;align-items:center;gap:8px;height:32px}.r .a{color:var(--ac)}.r .w1{color:var(--t2)}.r .x{margin-left:auto;font-size:12px;color:var(--t2);white-space:nowrap}.r .m{width:52px;text-align:right;font-size:12px}
.dot{width:8px;height:8px;border-radius:50%;background:var(--info);margin:0 3px;flex:none}.ring{width:9px;height:9px;border-radius:50%;border:1.3px solid var(--t2);margin:0 3px;flex:none}
.pb{height:4px;border-radius:2px;background:#ffffff22;overflow:hidden;display:flex}.pb i{background:var(--ok);display:block}.pb u{background:var(--warn);display:block}.mini{width:52px;margin-left:8px;display:inline-flex;vertical-align:middle}
.st{display:flex;gap:10px;padding:6px 12px;border:1px solid transparent}.bx{width:16px;height:16px;border:1.3px solid var(--t2);border-radius:3px;margin-top:2px;flex:none;display:flex;align-items:center;justify-content:center;font-size:12px;line-height:1}.bx.d{border-color:var(--ok);color:var(--ok)}.bx.x{border-color:var(--warn);color:var(--warn);font-weight:700}
.st.done{color:var(--t2);padding:3px 12px}.st.done .when,.st .when{margin-left:auto;font-size:12px;color:var(--t2);white-space:nowrap}
.st.now{border:1.5px solid var(--ac);border-radius:6px;background:var(--panel);padding:12px;margin:6px 0;font-size:15px;line-height:22px}.see{color:var(--t2);font-size:14px;line-height:20px;margin-top:4px}.see b{color:#f3f2f2;font-weight:600}
.code{display:flex;align-items:center;gap:8px;margin:8px 0 2px;background:#141312;border:1px solid var(--line);border-radius:4px;padding:6px 8px 6px 10px;font:13px/18px Consolas,monospace}.code .bt{margin-left:auto;font-family:"Segoe UI"}
.acts{display:flex;gap:8px;margin-top:12px;align-items:center}
.part{font-weight:600;font-size:13px;margin:14px 12px 4px}.sm{font-size:12px;color:var(--t2)}.lnk{color:var(--ac)}
.f{border:1px solid var(--ac);border-radius:4px;background:#141312;padding:6px 10px;margin-top:10px}.car{display:inline-block;width:1px;height:15px;background:#f3f2f2;vertical-align:-2px}
.g2{display:grid;grid-template-columns:1fr 1fr;gap:20px;align-items:start}.k{white-space:nowrap}
table{border-collapse:collapse;font-size:13px}td{padding:3px 22px 3px 0;vertical-align:top}td:first-child{color:var(--ac);white-space:nowrap}
"""
REFRESH = '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M13.5 8a5.5 5.5 0 1 1-1.7-4M12.2 1v3.4H8.8"/></svg>'
AGE = f'<span class="cap">Changed 12 min ago · checked by an agent today 21:23 <span class="ib">{REFRESH}</span><span class="bt s">Check with the agent</span></span>'


def left(sel):
    rows = [("g", "weather-api", "6 ready · 2 waiting"), ("i" + (" sel" if sel else ""), "2. Test the forecast on the phone", "4 of 9"),
            ("i", "1. Approve the new rate limit", "2 min"), ("i", "3. Look at the new map colours", "3 min"),
            ("i w0", "5. Renew the certificate", "until 15 Jan"), ("g", "blog-engine", "1 ready"), ("g", "invoice-bot", "2 ready")]
    out = "".join(f'<div class="lr {c}"><span>{t}</span><span class="k">{k}</span></div>' for c, t, k in rows)
    return f'<div class="lp"><div class="tabs"><span>Chats</span><span>Waits for you</span><span class="on">Tasks<span class="pill">9</span></span><span>News</span><span>Stats</span></div>{out}</div>'


def chats():
    def chat(mark, name, words, time, cls=""):
        return f'<div class="ch {cls}"><span class="mk">{mark}</span><div><div class="c1"><span>{name}</span><span class="k">{time}</span></div><div class="c2">{words}</div></div></div>'
    ring, ask, work, done = ('<span class="ring"></span>', '<b style="color:var(--warn)">?</b>', '<span class="dot"></span>', '<b style="color:var(--ok)">✓</b>')
    out = '<div class="lr g"><span>★ Favorites</span><span class="k">3</span></div>'
    out += chat(ring, "Add Stripe checkout to the cart", "Last: The checkout is live on the test shop.", "3 min")
    out += chat(ask, "Choose the forecast storage", "Which database should the weather-api use?", "1 min", "sel")
    out += chat(work, "Fix the flaky forecast cache test", "Editing a file", "42 s")
    out += '<div class="lr g"><span>blog-engine</span><span class="k">2</span></div>'
    out += chat(work, "Draft the launch post", "Thinking", "2 min") + chat(ring, "Add an RSS feed", "Last: The feed is ready.", "40 min")
    out += '<div class="lr g"><span>invoice-bot</span><span class="k">2</span></div>'
    out += chat(done, "Read invoices from PDF", "Last: 38 of 40 sample invoices are read.", "14 min") + chat(ring, "Retry failed webhooks", "You stopped it", "55 min")
    out += '<div class="lr g" style="color:var(--info)"><span>✻ Cold chats</span><span class="k">1 chat · 5 days</span></div>'
    return f'<div class="lp"><div class="tabs"><span class="on">Chats</span><span>Waits for you</span><span>Tasks<span class="pill">9</span></span><span>News</span><span>Stats</span></div>{out}</div>'


def window(side, body, title):
    return f'<div class="w"><div class="top">Fleet<b>⚙ ⊼ — □ ✕</b></div><div class="parts">{side}<div class="rp"><div class="h">{title}</div><div class="tabs"><span>Stats</span><span class="on">Tasks<span class="pill">6</span></span></div><div class="b">{body}</div></div></div></div>'


def row(sign, name, side, time, c="a", prog=""):
    return f'<div class="r"><span class="{sign}"></span><span class="{c}">{name}</span>{prog}<span class="x">{side}</span><span class="m">{time}</span></div>'


def bar(done, wrong, total, cls=""):
    return f'<span class="pb {cls}"><i style="width:{100*done/total}%"></i><u style="width:{100*wrong/total}%"></u></span>'


LIST = f"""<div class="hd">Your tasks in weather-api · 8 tasks, about 1 h{AGE}</div><div class="sm">6 ready, about 40 min · 2 waiting, about 20 min</div>
<div class="go"><div><b>Continue 2. Test the forecast on the phone</b><small>You are at step 5 of 9 · last tick 14 min ago</small></div><span class="bt p">Continue <i>Enter</i></span></div>
{row('dot','2. Test the forecast on the phone','test','3 min',prog='<span class="sm">4 of 9</span>'+bar(4,0,9,'mini'))}{row('dot','1. Approve the new rate limit','decision','2 min')}{row('dot','3. Look at the new map colours','test','3 min')}{row('dot','4. Try the alerts with the sound off','test','10 min')}{row('dot','6. Read the two pages about the storage','decision','15 min')}{row('ring','5. Renew the certificate of the test server','until 15 Jan','–','w1')}{row('ring','7. Test the forecast in the car','the next release','20 min','w1')}"""

HEAD = """<div class="cap"><span class="lnk">‹ All tasks</span><span>Esc</span><span style="margin-left:auto">Open the file</span><span>·</span><span>Next task ›</span></div>
<div style="font-size:18px;line-height:26px;font-weight:600;margin-top:8px">2. Test the forecast on the phone</div>
<div class="sm" style="margin:2px 0 8px">Ready to test, on version 1.4 · you do: open the app and look at three screens</div>"""


def steps(now, wrong=False):
    s = '<div class="part">Part A. The first screen</div>'
    s += '<div class="st done"><span class="bx d">✓</span><span>1-3. The app is installed and opens</span><span class="when">by an agent, 21 Dec</span></div>'
    if wrong:
        s += '<div class="st done"><span class="bx x">!</span><span>4. Pull the list down. <span style="color:var(--warn)">You wrote: the spinner stays for a minute</span></span><span class="when">looks wrong, 21:41</span></div>'
    else:
        s += '<div class="st done"><span class="bx d">✓</span><span>4. Pull the list down</span><span class="when">you, 21:41</span></div>'
    return s + '<div class="part">Part B. Another town</div>' + now + """
<div class="st"><span class="bx"></span><span>6. Turn the phone to the side.<div class="see">You see: the week as a chart.</div></span></div>
<div class="st"><span class="bx"></span><span>7. Tap <b>Share</b>.<div class="see">You see: the share sheet of the phone, with a picture of the chart.</div></span></div>
<div class="st"><span class="bx"></span><span>8. Tap <b>Cancel</b>.</span></div><div class="st"><span class="bx"></span><span>9. Close the app.</span></div>
<div class="sm" style="margin:14px 12px 0">Done when: steps 4 to 9 work.</div><div class="sm lnk" style="margin:4px 12px 0">› Why and history</div>"""


NOW = """<div class="st now"><span class="bx"></span><div style="flex:1">5. Search for this town and tap the first result.
<div class="code">Kyiv, Ukraine<span class="bt s">Copy <i>C</i></span></div><div class="see"><b>You see:</b> the forecast of Kyiv, with seven days.</div>
<div class="acts"><span class="bt p">Done <i>Space</i></span><span class="bt">Looks wrong <i>W</i></span></div></div></div>"""
WRONG = """<div class="st now" style="border-color:var(--warn)"><span class="bx x">!</span><div style="flex:1">5. Search for this town and tap the first result.
<div class="see"><b>You see:</b> the forecast of Kyiv, with seven days.</div>
<div class="f">Only five days show, and the last one is empty<span class="car"></span></div>
<div class="acts"><span class="bt p">Save and go on <i>Enter</i></span><span class="bt o">Send the report now <i>Ctrl+Enter</i></span><span class="sm">Esc cancels</span></div></div></div>"""
PROG = f'<div style="display:flex;align-items:center;gap:12px" class="sm"><div style="flex:1">{bar(4,0,9)}</div>4 of 9 done · about 3 min left</div>'
FIN = f"""{HEAD}<div style="display:flex;align-items:center;gap:12px" class="sm"><div style="flex:1">{bar(8,1,9)}</div>9 of 9 · 1 looks wrong</div>
<div class="st now" style="margin-top:14px;display:block"><b>You went through every step.</b><div class="see">Fleet copies this report and opens the chat. Press Ctrl+V and Enter there.</div>
<div class="code" style="display:block;font-family:inherit">2: steps 4, 6-9 done. Step 5 looks wrong: "Only five days show, and the last one is empty"</div>
<div class="acts"><span class="bt p">Copy the report and open the chat <i>Enter</i></span><span class="bt">Next task <i>N</i></span></div></div>
<div class="sm" style="margin:8px 2px">After it the list shows <b>Reported 21:52</b> at the task until an agent closes it.</div>"""

KEYS = """<table><tr><td>↑ ↓</td><td>go to another step or task</td><td class="lnk">Space</td><td>tick the step and go to the next one; on a ticked step: take the tick back</td></tr>
<tr><td>Enter</td><td>open the task, continue, send the report</td><td class="lnk">W</td><td>looks wrong: write what you saw</td></tr>
<tr><td>Esc</td><td>back to all tasks, then to the list</td><td class="lnk">C</td><td>copy the text or command of the step (again: the next one)</td></tr>
<tr><td>N · P</td><td>next or previous task</td><td class="lnk">F5</td><td>read the task files again</td></tr></table>"""

HTML = f"""<!doctype html><meta charset="utf-8"><title>Fleet: work through your tasks</title><style>{CSS}</style>
<h1>Fleet: work through your tasks (stage D10)</h1><p class="n">Invented tasks. The right part gets a second page, Tasks, next to Stats.</p>
<h2>1. From the chat list: a task, step by step</h2><p class="n">Your chats stay at the left. The right part shows the tasks of the picked chat's project. It keeps the page Tasks while you go through your chats, and your place in each task.</p>
<section id="s1">{window(chats(), HEAD + PROG + steps(NOW), "Choose the forecast storage")}</section>
<h2>2. From the chat list: all tasks of the project</h2><p class="n">Continue brings you back to your place, also after a restart. At the top right: how old the list is, the update icon, and the button that asks an agent to check the tasks.</p>
<section id="s2">{window(chats(), LIST, "Choose the forecast storage")}</section>
<h2>2b. The second way in: the Tasks tab, with the tasks of all projects</h2><p class="n">A click on a task there opens the same page at the right. The title is then the project's name.</p>
<section id="s2b">{window(left(True), HEAD + PROG, "weather-api")}</section>
<h2>3. A step looks wrong, and the end of a task</h2><section id="s3" class="g2"><div class="w"><div class="b">{HEAD}{steps(WRONG)}</div></div><div class="w"><div class="b">{FIN}</div></div></section>
<h2>4. The Stats page and the keys</h2><section id="s4" class="g2"><div class="w"><div class="b"><div class="hd">Your tasks in weather-api · 8 tasks, about 1 h<span class="cap">12 min ago <span class="ib">{REFRESH}</span></span></div><div class="sm">6 ready, about 40 min · 2 waiting, about 20 min</div>
{row('dot','2. Test the forecast on the phone','test','3 min',prog='<span class="sm">4 of 9</span>'+bar(4,0,9,'mini'))}{row('dot','1. Approve the new rate limit','decision','2 min')}<div class="sm">A click opens the task on the Tasks page, no longer in VS Code.</div></div></div><div class="w"><div class="b">{KEYS}</div></div></section>"""
Path("design/fleet/task-walk/index.html").write_text(HTML, encoding="utf-8")
