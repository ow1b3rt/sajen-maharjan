"""Generate the original projected surface, archive diagrams and social card."""
from math import sin, hypot
from pathlib import Path

root = Path(__file__).resolve().parents[1] / "assets"
root.mkdir(exist_ok=True)


def point(x, y, z=0):
    return 260 + (x - y) * 23, 208 + (x + y) * 11 - z * 104


def surface(x, y):
    radius = hypot(x, y) * 2.02
    return (sin(radius) / radius if radius else 1) * 1.24


def poly(points, color, width, opacity=1):
    data = " ".join(f"{x:.1f},{y:.1f}" for x, y in points)
    return f'<polyline points="{data}" fill="none" stroke="{color}" stroke-width="{width}" opacity="{opacity:.2f}"/>'


grid = []
for i in range(-5, 6):
    grid.append(poly([point(i, -5), point(i, 5)], "#35552b", .55, .65))
    grid.append(poly([point(-5, i), point(5, i)], "#35552b", .55, .65))

mesh = []
for i in range(33):
    current = -4.8 + i * .3
    other = [-4.8 + j * 9.6 / 86 for j in range(87)]
    alpha = .38 + (1 - abs(current) / 4.8) * .5
    for xy in [[(current, b) for b in other], [(a, current) for a in other]]:
        mesh.append(poly([point(a, b, surface(a, b)) for a, b in xy], "#a6ff69", .72, alpha))

svg = f"""<svg xmlns="http://www.w3.org/2000/svg" width="520" height="365" viewBox="0 0 520 365">
<defs><pattern id="dot" width="12" height="12" patternUnits="userSpaceOnUse"><path d="M.5 0v1" stroke="#365031" opacity=".58"/></pattern></defs>
<path fill="#0d150d" d="M0 0h520v365H0z"/><path fill="url(#dot)" d="M0 0h520v365H0z"/>
<path d="M17 36V17h20m446 0h20v19M17 329v19h20m446 0h20v-19" fill="none" stroke="#547446"/>
<path d="m30 208 230 110 230-110M260 318v20" fill="none" stroke="#59784a" stroke-dasharray="2 4"/>
{''.join(grid)}{''.join(mesh)}
<path d="m260 79 40-24h87" stroke="#ff786d" fill="none"/><circle cx="260" cy="79" r="3" fill="#ff786d"/>
<g fill="#a2be91" font-size="10" font-family="monospace"><text x="26" y="51">Z</text><text x="479" y="231">X</text><text x="30" y="231">Y</text><text x="28" y="331">[-5, 5]²</text><text x="414" y="331">32 × 32</text></g>
<text x="389" y="58" fill="#ff867a" font-size="10" font-family="monospace">r = 0</text>
</svg>"""
(root / "surface.svg").write_text(svg, encoding="utf-8")

diagrams = {
    "signal": '<path d="M4 29h10l3-7 4 14 5-20 5 26 5-31 6 36 5-25 5 11 5-8 4 4h25" fill="none" stroke="#b3f579" stroke-width="1.3"/><path d="M4 41h25l4-3 6 7 4-11 5 9 5-4 4 2h29" fill="none" stroke="#ff786d"/>',
    "sensor": '<g fill="none" stroke="#b3f579"><path d="M7 49 27 41 36 18 48 22 52 33 60 27 58 13 47 9 33 14 19 37Z"/><path d="M27 41 24 34m13-16 1 17m10-13 14-4m-10 15 25-6M56 19q10-7 22 0m-22 7q9 6 21 1"/></g><circle cx="53" cy="22" r="3" fill="#ff786d"/>',
    "network": '<path d="m13 33 22-17 20 24 22-19m-64 12 42 7m-20-24 42 5" stroke="#8ac85c" fill="none"/><g fill="#111a10" stroke="#b3f579" stroke-width="1.4"><circle cx="13" cy="33" r="4"/><circle cx="35" cy="16" r="4"/><circle cx="55" cy="40" r="4"/><circle cx="77" cy="21" r="4"/></g><circle cx="55" cy="40" r="1.8" fill="#ff786d"/>',
}
for name, diagram in diagrams.items():
    (root / f"{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 90 58" width="90" height="58"><path fill="#111a10" d="M0 0h90v58H0z"/><path d="M3 13h84M3 29h84M3 45h84M15 3v52M30 3v52M45 3v52M60 3v52M75 3v52" stroke="#293c24" stroke-width=".5"/>{diagram}</svg>', encoding="utf-8")
