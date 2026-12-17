"""Draw option icons for Voronoi Cutouts' Extent choice in SolidCraft's icon style.

Isometric slab in the grey roles, the cut in the blue roles: "Through all" shows the background
through the hole, "Depth" a pale-blue pocket floor. Run: python3 extent_icons.py OUT_DIR
"""
import sys, math, os
C = math.cos(math.radians(30))
L, T = 32.0, 6.0                     # slab plan size and thickness (icon units)
HOLE = [(-11, -10), (6, -12.5), (13.5, -1), (6, 11.5), (-10, 7.5)]   # a Voronoi-like cell, counter-clockwise
INK, P1, P2, P3 = '#34465b', '#e2e8ef', '#b8c3cf', '#8e9faf'
A1, A2, A3 = '#b9ddf8', '#328bd3', '#236ead'

def p(x, y, z):
    return (32 + (x - y) * C, 32 + (x + y) * 0.5 - (z - T / 2))

def path(pts, close=True):
    s = 'M' + ' L'.join(f'{x:.2f} {y:.2f}' for x, y in pts)
    return s + (' Z' if close else '')

def stroke(w=2.55):
    return f'fill="none" stroke="{INK}" stroke-width="{w}" stroke-linejoin="round" stroke-linecap="round"'

def icon(title, floor_z):
    h = L / 2
    top = [p(-h, -h, T), p(h, -h, T), p(h, h, T), p(-h, h, T)]
    left = [p(-h, h, T), p(h, h, T), p(h, h, 0), p(-h, h, 0)]          # face y = +h, screen-left
    right = [p(h, -h, T), p(h, h, T), p(h, h, 0), p(h, -h, 0)]         # face x = +h, screen-right
    opening = [p(x, y, T) for x, y in HOLE]
    walls = []
    n = len(HOLE)
    for i in range(n):
        (x0, y0), (x1, y1) = HOLE[i], HOLE[(i + 1) % n]
        nx, ny = -(y1 - y0), x1 - x0                 # inward normal of a counter-clockwise polygon
        if nx + ny <= 0:
            continue                                 # faces away from the viewer: hidden
        colour = A2 if nx - ny < 0 else A3           # facing screen-left lighter, screen-right darker
        quad = [p(x0, y0, T), p(x1, y1, T), p(x1, y1, floor_z), p(x0, y0, floor_z)]
        walls.append(f'<path d="{path(quad)}" fill="{colour}"/>')
    floor = ''
    if floor_z > 0:
        fl = [p(x, y, floor_z) for x, y in HOLE]
        floor = f'<path d="{path(fl)}" fill="{A1}"/>'
    sil = [p(-h, -h, T), p(h, -h, T), p(h, -h, 0), p(h, h, 0), p(-h, h, 0), p(-h, h, T)]
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <title>{title}</title>
  <defs>
    <mask id="punch" maskUnits="userSpaceOnUse" x="0" y="0" width="64" height="64"><path d="M0 0 L64 0 L64 64 L0 64 Z" fill="white"/><path d="{path(opening)}" fill="black"/></mask>
    <clipPath id="open"><path d="{path(opening)}"/></clipPath>
  </defs>
  <path d="{path(left)}" fill="{P2}"/>
  <path d="{path(right)}" fill="{P3}"/>
  <path d="{path(top)}" fill="{P1}" mask="url(#punch)"/>
  <g clip-path="url(#open)">
    {floor}
    {''.join(walls)}
  </g>
  <path d="{path(opening)}" {stroke(2.55)}/>
  <path d="{path(sil)}" {stroke(2.55)}/>
  <path d="{path([p(-h, h, T), p(h, h, T), p(h, -h, T)], close=False)} M{p(h, h, T)[0]:.2f} {p(h, h, T)[1]:.2f} L{p(h, h, 0)[0]:.2f} {p(h, h, 0)[1]:.2f}" {stroke(2.55)}/>
</svg>
'''

out = sys.argv[1]; os.makedirs(out, exist_ok=True)
open(f'{out}/extent-through.svg', 'w').write(icon('Through all', 0))
open(f'{out}/extent-depth.svg', 'w').write(icon('Depth', T * 0.5))
print('written', out)
