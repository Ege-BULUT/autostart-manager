"""Builds docs/banner.svg: the README's centred, animated title (text as paths, no web fonts)."""
import base64, io, sys
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from PIL import Image

root = Path(__file__).resolve().parents[2]

def text_path(font_file, text, size, weight, tracking=0.0):
    f = instancer.instantiateVariableFont(TTFont(font_file), {"wght": weight})
    gs, cmap, hmtx = f.getGlyphSet(), f.getBestCmap(), f["hmtx"]
    upm = f["head"].unitsPerEm
    s = size / upm
    x, d = 0.0, []
    for ch in text:
        g = cmap[ord(ch)]
        pen = SVGPathPen(gs)
        gs[g].draw(TransformPen(pen, (s, 0, 0, -s, x, 0)))
        d.append(pen.getCommands())
        x += hmtx[g][0] * s + tracking * size
    return " ".join(d), x - tracking * size

W, H = 1000, 330
title, tw = text_path(root / "assets/fonts/Sora[wght].ttf", "AutoStart Manager", 76, 600, -0.03)
by, bw = text_path(root / "assets/fonts/Figtree[wght].ttf", "BY KABUTOGAMES", 15, 600, 0.28)

# The mask, tinted brass through its alpha, as a small embedded PNG.
m = Image.open(root / "assets/kabuto-mask.png").convert("RGBA").resize((176, 176), Image.LANCZOS)
buf = io.BytesIO(); m.save(buf, "PNG", optimize=True)
mask64 = base64.b64encode(buf.getvalue()).decode()

# Six startup rows: each switch flips off in turn, the way the app turns things off.
rows = []
for i in range(6):
    x = 500 - 3 * 62 + i * 62 + 6
    delay = 0.35 * i
    rows.append(f'''<g transform="translate({x} 286)">
  <rect class="trk" width="44" height="22" rx="11" style="animation-delay:{delay:.2f}s"/>
  <circle class="knb" cx="33" cy="11" r="7" style="animation-delay:{delay:.2f}s"/>
</g>''')

svg = f'''<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="AutoStart Manager by KabutoGames">
<defs>
<linearGradient id="brass" x1="0" y1="0" x2="0" y2="1">
<stop offset="0" stop-color="#f0c877"/><stop offset=".55" stop-color="#c8963e"/><stop offset="1" stop-color="#8a5f1c"/></linearGradient>
<linearGradient id="sheen" x1="-300" y1="0" x2="-80" y2="0" gradientUnits="userSpaceOnUse">
<stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".5" stop-color="#fff" stop-opacity=".55"/><stop offset="1" stop-color="#fff" stop-opacity="0"/>
<animateTransform attributeName="gradientTransform" type="translate" values="0 0;1400 0" dur="6s" repeatCount="indefinite"/></linearGradient>
<linearGradient id="rule" x1="0" x2="1"><stop offset="0" stop-color="#c8963e" stop-opacity="0"/><stop offset=".5" stop-color="#c8963e"/><stop offset="1" stop-color="#c8963e" stop-opacity="0"/></linearGradient>
<mask id="m"><image x="0" y="0" width="88" height="88" xlink:href="data:image/png;base64,{mask64}"/></mask>
<radialGradient id="glow"><stop offset="0" stop-color="#c8963e" stop-opacity=".35"/><stop offset="1" stop-color="#c8963e" stop-opacity="0"/></radialGradient>
</defs>
<style>
.helm {{ animation: bob 3.2s ease-in-out infinite; transform-origin: 500px 60px; }}
@keyframes bob {{ 0%, 100% {{ transform: translateY(0); }} 50% {{ transform: translateY(-6px); }} }}
.glow {{ animation: pulse 3.2s ease-in-out infinite; }}
@keyframes pulse {{ 0%, 100% {{ opacity: .55; }} 50% {{ opacity: 1; }} }}
.trk {{ fill: #c8963e; animation: trk 4.2s ease-in-out infinite; }}
.knb {{ fill: #1a1206; animation: knb 4.2s ease-in-out infinite; }}
@keyframes trk {{ 0%, 30% {{ fill: #c8963e; }} 42%, 88% {{ fill: #3a3631; }} 100% {{ fill: #c8963e; }} }}
@keyframes knb {{ 0%, 30% {{ transform: translateX(0); fill: #1a1206; }} 42%, 88% {{ transform: translateX(-22px); fill: #ece6da; }} 100% {{ transform: translateX(0); fill: #1a1206; }} }}
@media (prefers-reduced-motion: reduce) {{ .helm, .glow, .trk, .knb {{ animation: none; }} }}
</style>
<rect x="1" y="1" width="{W - 2}" height="{H - 2}" rx="22" fill="#0e0d0c" stroke="#2a2520"/>
<ellipse class="glow" cx="500" cy="62" rx="120" ry="70" fill="url(#glow)"/>
<g class="helm"><g transform="translate(456 18)"><rect width="88" height="88" fill="url(#brass)" mask="url(#m)"/></g></g>
<g transform="translate({500 - tw / 2:.1f} 196)"><path d="{title}" fill="#ece6da"/><path d="{title}" fill="url(#sheen)"/></g>
<rect x="380" y="222" width="240" height="1.2" fill="url(#rule)"/>
<g transform="translate({500 - bw / 2:.1f} 252)"><path d="{by}" fill="#c8963e"/></g>
{chr(10).join(rows)}
</svg>
'''
(root / "docs/banner.svg").write_text(svg, encoding="utf-8")
print("banner.svg", len(svg) // 1024, "KB", "title width", round(tw))
