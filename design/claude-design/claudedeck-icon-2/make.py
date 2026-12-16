"""ClaudeDeck icon, round 2 (2026-12-16): writes the four option SVGs and a
preview PNG. Every SVG holds only <rect> elements on a 32 grid with even
numbers, so tools/claudedeck-icon.py can render it and 16 px stays sharp."""
import importlib.util, os, sys
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))

def r(x, y, w, h, rx, fill, op=None):
    o = f' fill-opacity="{op}"' if op is not None else ""
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}"{o}/>'

D, A, L = "#1c1a19", "#e1ad66", "#f3f2f2"
OPTIONS = {
    "a": ("Fanned deck", [r(10,2,20,14,3,"#a8743a"), r(6,6,22,16,3,"#c98f4c"), r(2,12,24,18,4,A),
                          r(6,16,14,4,2,D), r(6,22,10,4,2,D)]),
    "b": ("Dark deck", [r(0,0,32,32,7,A), r(2,2,28,28,6,D), r(10,4,12,2,1,A,".45"), r(8,8,16,2,1,A,".7"),
                        r(6,12,20,16,3,A), r(10,16,12,2,1,D), r(10,22,8,2,1,D)]),
    "c": ("Chat bubbles", [r(10,2,20,14,4,"#8fb0d0"), r(24,14,4,6,1,"#8fb0d0"),
                           r(2,10,22,16,4,A), r(6,24,4,6,1,A), r(6,14,14,4,2,D), r(6,20,10,4,2,D)]),
    "d": ("Amber tile, dark cards", [r(0,0,32,32,7,A), r(12,4,16,12,2,"#9c794b"), r(8,8,18,14,2,"#6b5538"),
                                     r(4,12,20,16,3,D), r(8,16,12,2,1,L), r(8,22,8,2,1,A)]),
}

def svg(parts):
    return '<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">' + "".join(parts) + "</svg>"

spec = importlib.util.spec_from_file_location("ci", os.path.join(ROOT, "tools", "claudedeck-icon.py"))
ci = importlib.util.module_from_spec(spec); spec.loader.exec_module(ci)

SIZES = [16, 20, 24, 32, 48]
font = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 22)
bold = ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf", 26)
W, ROW = 1180, 210
sheet = Image.new("RGB", (W, ROW * len(OPTIONS) + 20), "#ffffff")
dr = ImageDraw.Draw(sheet)
for n, (key, (name, parts)) in enumerate(OPTIONS.items()):
    text = svg(parts)
    open(os.path.join(HERE, f"claudedeck-icon-{key}.svg"), "w", encoding="utf-8", newline="\n").write(text)
    y0 = 10 + n * ROW
    dr.text((20, y0 + 6), f"{key.upper()}. {name}", fill="#1b1b1b", font=bold)
    big = ci.render(text, 128)
    sheet.paste(big, (20, y0 + 50), big)
    for band, (bg, fg) in enumerate([("#f3f3f3", "#5d5d5d"), ("#202020", "#c8c8c8")]):
        bx, by = 180, y0 + 50 + band * 70
        dr.rounded_rectangle([bx, by, bx + 560, by + 62], 8, fill=bg)
        x = bx + 16
        for s in SIZES:
            im = ci.render(text, s)
            sheet.paste(im, (x, by + 31 - s // 2), im)
            x += s + 22
        # true 16 px, shown 4x so the pixels can be seen
        z = ci.render(text, 16).resize((56, 56), Image.Resampling.NEAREST)
        sheet.paste(z, (bx + 480, by + 3), z)
    dr.text((760, y0 + 60), "left: 16, 20, 24, 32, 48 px", fill="#5d5d5d", font=font)
    dr.text((760, y0 + 92), "right end: the real 16 px, 4x", fill="#5d5d5d", font=font)
    dr.text((760, y0 + 124), "top: light taskbar, bottom: dark", fill="#5d5d5d", font=font)
out = os.path.join(HERE, "preview.png")
sheet.save(out)
print(out)
