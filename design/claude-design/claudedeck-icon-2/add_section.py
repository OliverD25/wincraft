"""Adds section 25 "A new ClaudeDeck icon (pick one)" to ClaudeDeck.dc.html.
Usage: python add_section.py <page in> <page out>"""
import os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
NOTES = {
 "a": "Three cards fanned out, the front one with two lines of a chat. No tile, so it stands on its own in the tray.",
 "b": "The same deck on the dark WinCraft tile with an amber ring; the cards behind show only as two edges.",
 "c": "Two chat bubbles, one behind the other: the most direct \"chats\" picture, but less of a deck.",
 "d": "The amber tile of today's icon, with dark cards fanned on it. Closest to what you have now.",
}
NAMES = {"a": "Fanned deck", "b": "Dark deck", "c": "Chat bubbles", "d": "Amber tile, dark cards"}
def icon(svg, px):
    inner = re.search(r"<svg[^>]*>(.*)</svg>", svg).group(1)
    return f'<svg width="{px}" height="{px}" viewBox="0 0 32 32" aria-hidden="true" style="flex:none;display:block">{inner}</svg>'
def strip(svg, bg, fg):
    cells = "".join(f'<div style="display:flex;flex-direction:column;align-items:center;gap:4px">{icon(svg,s)}<span style="font-size:12px;color:{fg}">{s}</span></div>' for s in (16, 24, 32, 48))
    return f'<div style="display:flex;align-items:flex-end;gap:14px;padding:10px 14px;background:{bg};border-radius:8px">{cells}</div>'
def palette_row(svg):
    return ('<div style="display:flex;align-items:center;gap:10px;padding:8px 12px;width:300px;background:var(--panel);border:1px solid var(--border);border-radius:8px">'
            f'{icon(svg,24)}<div><div style="font-size:14px;color:var(--text)">Open ClaudeDeck</div><div style="font-size:12px;color:var(--text2)">ClaudeDeck chats</div></div></div>')
cards = []
for k in "abcd":
    svg = open(os.path.join(HERE, f"claudedeck-icon-{k}.svg"), encoding="utf-8").read()
    cards.append(
      '<div style="display:flex;flex-direction:column;gap:10px;padding:16px;border:1px solid var(--border);border-radius:10px;background:var(--panel)">'
      f'<div style="font-size:16px;font-weight:600;color:var(--text)">{k.upper()}. {NAMES[k]}</div>'
      f'<div style="font-size:14px;color:var(--text2);max-width:520px">{NOTES[k]}</div>'
      '<div style="display:flex;gap:20px;align-items:flex-start;flex-wrap:wrap">'
      f'<div style="display:flex;flex-direction:column;gap:8px">{strip(svg,"#f3f3f3","#5d5d5d")}{strip(svg,"#202020","#c8c8c8")}{palette_row(svg)}</div>'
      f'{icon(svg,128)}</div>'
      f'<div style="font-size:12px;color:var(--text2)">Source: design/claude-design/claudedeck-icon-2/claudedeck-icon-{k}.svg</div></div>')
section = ('<section><h2>25. A new ClaudeDeck icon (decided 2026-12-16: Option A, Fanned deck)</h2>'
  '<p>You did not like the ClaudeDeck icon. Today the palette rows show a blue tile with sparkles, and the window, taskbar and tray show "Amber list" from section 12. '
  'One new icon would cover all of them: the tray, the taskbar button, the window title, the Plugins page tile and the palette rows. '
  'Four ideas of "a deck of Claude chats", each at 16, 24, 32 and 48 px on a light and a dark taskbar, as a palette row, and large. '
  'They use the WinCraft colours and plain rounded shapes on a 32 px grid, so 16 px stays sharp. None uses the Claude or Anthropic logo.</p>'
  '<div style="display:flex;flex-direction:column;gap:16px">' + "".join(cards) + '</div></section>')
page = open(sys.argv[1], encoding="utf-8").read()
anchor = "<section><h2>Rules</h2>"
assert page.count(anchor) == 1 and "<h2>25." not in page
page = page.replace(anchor, section + anchor)
open(sys.argv[2], "w", encoding="utf-8", newline="").write(page)
print(len(page.encode()))
