"""Expected volumes for the test cases, from the profile's geometry (not from a run).

Block: 40 x 20 x 20 mm = 16000 mm^3. A hole removes (profile area) x (depth).
Profile = circle + the part of the overhang triangle above the chord through the tangent points.
"""
import math


def area(r, angle_deg=45.0, flat_top=None, flat_bottom=None):
    """Profile area; a flat bottom adds the mirror image of a flat top's extra area below the circle."""
    a = _area(r, angle_deg, flat_top)
    if flat_bottom is not None:
        a += _area(r, angle_deg, flat_bottom) - math.pi * r * r
    return a


def _area(r, angle_deg=45.0, flat_top=None):
    t = math.radians(angle_deg)
    ty = r * math.cos(t)          # height of the tangent points
    half = r * math.sin(t)        # half the chord between them
    apex = r / math.cos(t)
    central = 2 * t               # the tangent points sit at 90 deg +- t, so the cap above the chord spans 2t
    cap = r * r / 2 * (central - math.sin(central))
    tri = half * (apex - ty)      # triangle chord-apex
    if flat_top is not None and r + flat_top < apex:
        y = r + flat_top
        x = (apex - y) / math.tan(t)
        tri -= x * (apex - y)     # remove the small triangle above the flat top
    return math.pi * r * r - cap + tri


BLOCK = 40 * 20 * 20
if __name__ == "__main__":
    a = area(2.5)
    print("teardrop d5 45 through 40:", a, BLOCK - a * 40)
    b = area(4.0, flat_top=0.3)
    print("truncated d8 0.3 depth 12:", b, BLOCK - b * 12)
    c = area(3.0, angle_deg=30)
    print("teardrop d6 30deg, two holes through 20 (+Y face):", c, BLOCK - 2 * c * 20)
    print("check r5 45:", area(5.0))


def centroid_y(r, angle_deg=45.0, flat_top=None, flat_bottom=None, n=200000):
    """Height of the profile's centroid above the hole axis, from a fine polygon."""
    t = math.radians(angle_deg)
    apex = r / math.cos(t)

    def arc(a0, a1):
        return [(r * math.cos(a0 + (a1 - a0) * i / n), r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]

    def cap(gap, sign):            # from right to left above (sign 1), from left to right below (sign -1)
        if gap is not None and r + gap < apex:
            y = r + gap
            x = (apex - y) / math.tan(t)
            return [(sign * x, sign * y), (-sign * x, sign * y)]
        return [(0.0, sign * apex)]

    if flat_bottom is None:
        pts = arc(math.pi / 2 + t, math.pi / 2 - t + 2 * math.pi)   # left tangent point down round to the right one
    else:
        pts = arc(math.pi / 2 + t, 3 * math.pi / 2 - t) + cap(flat_bottom, -1) + arc(3 * math.pi / 2 + t, 5 * math.pi / 2 - t)
    pts += cap(flat_top, 1)
    a = cy = 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        c = x0 * y1 - x1 * y0
        a += c
        cy += (y0 + y1) * c
    return cy / (3 * a)


def com_z(r, depth, holes=1, **kw):
    """Block centre z = 10; holes centred at z = 10."""
    removed = area(r, **kw) * depth * holes
    return (BLOCK * 10 - removed * (10 + centroid_y(r, **kw))) / (BLOCK - removed)


if __name__ == "__main__":
    print("com z case1:", com_z(2.5, 40))
    print("com z case2:", com_z(4.0, 12, flat_top=0.3))
    print("com z case3:", com_z(3.0, 20, holes=2, angle_deg=30))
    print("com z r5 proto:", com_z(5.0, 40))
