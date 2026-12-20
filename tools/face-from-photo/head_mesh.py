#!/usr/bin/env python3
"""Watertight multi-body 3D head mesh generator for SolidCraft figurines (v2).

Builds anatomical multi-body head meshes from aligned MediaPipe 478 3D landmarks
and photo-extracted traits/blendshapes:
- Normalized to 10.0 mm bare chin-to-crown height, bare chin at Z=0, facing -Y, +Z up
  (neck extends smoothly below Z=0 to ~-3.2 mm for sturdy seating onto a figurine torso).
- Smooth per-vertex normals (`vn`) and outward-verified winding on every closed body.
- Blendshape-driven mouth neutralization (`jawOpen`, `mouthSmileLeft/Right`, `cheekSquint`)
  closing wide smiles cleanly into serene sculpted lips while leaving calm mouths untouched.
- Larger, calmer dark irises tucked subtly beneath the upper eyelid margin.
- Gentle nose-tip relaxation removing grazing specular pinch highlights.
- Polished parametric hair silhouettes (`none`, `buzz`, `short`, `short_curly`, `receding`,
  `sides`, `curly`/`afro`, `medium`/`bob`, `long`, `bun`) with zero open hairline seams.
- Toy-safe FDM durability floor (>=0.50 mm thickness at 10 mm head height on glasses rims
  and sturdy outer ear rims, with glasses bridge/temples firmly anchored).
- Strict <=4-color Snapmaker U1 default mode (`head_skin` incl. lips, `eye_white`, `eye_dark`,
  `brows`, `hair`, `beard`, `glasses`), plus `--full-color` separating `lips` and iris color.
"""
from collections import Counter
import math
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
CANON_OBJ = HERE / "data" / "canonical_face_model.obj"

FACE_OVAL_ORDER = [
    10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288,
    397, 365, 379, 378, 400, 377, 152, 148, 176, 149, 150, 136,
    172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109,
]

UPPER_LIP_OUTER = [61, 185, 40, 39, 37, 0, 267, 269, 270, 409, 291]
UPPER_LIP_INNER = [78, 191, 80, 81, 82, 13, 312, 311, 310, 415, 308]
LOWER_LIP_OUTER = [61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291]
LOWER_LIP_INNER = [78, 95, 88, 178, 87, 14, 317, 402, 318, 324, 308]

BROW_R = [70, 63, 105, 66, 107]
BROW_L = [336, 296, 334, 293, 300]

U1_WHITE = "#f3f1ec"
U1_DARK = "#1d1a18"
CLAY_COLOR = "#c8beb4"

LIGHT_HAIR_HEXES = {"#e6e2da", "#dcdad5", "#8f8b86", "#94908c", "#d0ad6a"}

# Canonical trait -> mesh style mapping
HAIR_STYLE_MAP = {
    "none": "none",
    "buzz": "buzz",
    "short": "short",
    "short_curly": "short_curly",
    "receding": "receding",
    "sides": "sides",
    "curly": "curly",
    "afro": "curly",
    "medium": "bob",
    "bob": "bob",
    "long": "long",
    "bun": "bun",
}

CANONICAL_HEIGHT_MM = 10.0  # Bare chin (Z=0) to bare crown (Z=10)


def _load_canonical_faces():
    faces = []
    for line in CANON_OBJ.read_text(encoding="utf-8").splitlines():
        if line.startswith("f "):
            faces.append([int(p.split("/")[0]) - 1 for p in line.split()[1:]])
    return np.array(faces, dtype=np.int32)


CANON_FACES = _load_canonical_faces()


def smoothstep(a, b, x):
    if abs(b - a) < 1e-9:
        return 1.0 if x >= b else 0.0
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


def to_solidcraft_mm(pts_cm):
    """Convert MediaPipe aligned 3D coords (cm: +X left, +Y up, +Z out) to SolidCraft mm
    (facing -Y, +Z up, +X viewer's right / face's left, chin near Z=0 before final exact normalization).
    """
    pts = np.asarray(pts_cm, dtype=float)
    scale = CANONICAL_HEIGHT_MM / 20.8
    x = pts[:, 0] * scale
    y = -pts[:, 2] * scale
    z = (pts[:, 1] + 9.40) * scale
    return np.stack([x, y, z], axis=1)


def compute_vertex_normals(V, F):
    V = np.asarray(V, dtype=float)
    F = np.asarray(F, dtype=np.int32)
    N = np.zeros_like(V)
    if len(V) == 0 or len(F) == 0:
        return N
    v0, v1, v2 = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    fn = np.cross(v1 - v0, v2 - v0)
    np.add.at(N, F[:, 0], fn)
    np.add.at(N, F[:, 1], fn)
    np.add.at(N, F[:, 2], fn)
    ln = np.linalg.norm(N, axis=1, keepdims=True)
    return N / np.maximum(ln, 1e-12)


def merge_meshes(parts):
    vs, fs = [], []
    off = 0
    for V, F in parts:
        V = np.asarray(V, dtype=float)
        F = np.asarray(F, dtype=np.int32)
        if len(V) == 0 or len(F) == 0:
            continue
        vs.append(V)
        fs.append(F + off)
        off += len(V)
    if not vs:
        return np.zeros((0, 3)), np.zeros((0, 3), dtype=np.int32)
    return np.vstack(vs), np.vstack(fs)


def signed_volume(V, F):
    if len(F) == 0:
        return 0.0
    v0, v1, v2 = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    return float(np.sum(np.einsum("ij,ij->i", v0, np.cross(v1, v2))) / 6.0)


def ensure_outward(V, F):
    if len(F) > 0 and signed_volume(V, F) < 0:
        return V, F[:, [0, 2, 1]].copy()
    return V, F


def loop_subdivide(V, F, boundary_fixed=False):
    V = np.asarray(V, dtype=float)
    F = np.asarray(F, dtype=np.int32)
    nV = len(V)
    edge_faces, edge_opp = {}, {}
    for fi, (a, b, c) in enumerate(F):
        for u, v, opp in ((a, b, c), (b, c, a), (c, a, b)):
            key = (min(u, v), max(u, v))
            edge_faces.setdefault(key, []).append(fi)
            edge_opp.setdefault(key, []).append(opp)
    adj = [set() for _ in range(nV)]
    b_adj = [set() for _ in range(nV)]
    for (u, v), flist in edge_faces.items():
        adj[u].add(v)
        adj[v].add(u)
        if len(flist) == 1:
            b_adj[u].add(v)
            b_adj[v].add(u)
    new_V = np.zeros_like(V)
    for i in range(nV):
        if b_adj[i]:
            if boundary_fixed or len(b_adj[i]) != 2:
                new_V[i] = V[i]
            else:
                nb = list(b_adj[i])
                new_V[i] = 0.75 * V[i] + 0.125 * (V[nb[0]] + V[nb[1]])
        else:
            nb = list(adj[i])
            k = len(nb)
            if k == 0:
                new_V[i] = V[i]
                continue
            beta = (
                3.0 / 16.0
                if k == 3
                else (0.625 - (0.375 + 0.25 * math.cos(2.0 * math.pi / k)) ** 2) / k
            )
            new_V[i] = (1.0 - k * beta) * V[i] + beta * V[nb].sum(axis=0)
    edge_mid_idx = {}
    mid_pts = []
    for (u, v), flist in edge_faces.items():
        edge_mid_idx[(u, v)] = nV + len(mid_pts)
        if len(flist) == 2:
            o1, o2 = edge_opp[(u, v)]
            mid_pts.append(0.375 * (V[u] + V[v]) + 0.125 * (V[o1] + V[o2]))
        else:
            mid_pts.append(0.5 * (V[u] + V[v]))
    all_V = np.vstack([new_V, np.array(mid_pts)]) if mid_pts else new_V
    new_F = []
    for a, b, c in F:
        mab = edge_mid_idx[(min(a, b), max(a, b))]
        mbc = edge_mid_idx[(min(b, c), max(b, c))]
        mca = edge_mid_idx[(min(c, a), max(c, a))]
        new_F.extend([[a, mab, mca], [b, mbc, mab], [c, mca, mbc], [mab, mbc, mca]])
    return all_V, np.array(new_F, dtype=np.int32)


def taubin_smooth(V, F, iters=3, lam=0.45, mu=-0.46, mask=None):
    V = V.copy().astype(float)
    nV = len(V)
    adj = [set() for _ in range(nV)]
    for a, b, c in F:
        adj[a].update((b, c))
        adj[b].update((a, c))
        adj[c].update((a, b))
    adj_list = [np.array(list(s), dtype=np.int32) for s in adj]
    w = np.ones(nV) if mask is None else np.asarray(mask, dtype=float)
    for _ in range(iters):
        for factor in (lam, mu):
            nxt = V.copy()
            for i in range(nV):
                if w[i] <= 1e-6 or len(adj_list[i]) == 0:
                    continue
                nxt[i] = V[i] + w[i] * factor * (V[adj_list[i]].mean(axis=0) - V[i])
            V = nxt
    return V


def uv_sphere(center, radii, n_lat=18, n_lon=26):
    cx, cy, cz = center
    rx, ry, rz = radii
    verts = [[cx, cy, cz + rz]]
    for i in range(1, n_lat):
        phi = math.pi * i / n_lat
        sp, cp = math.sin(phi), math.cos(phi)
        for j in range(n_lon):
            th = 2.0 * math.pi * j / n_lon
            verts.append([cx + rx * sp * math.cos(th), cy + ry * sp * math.sin(th), cz + rz * cp])
    bot = len(verts)
    verts.append([cx, cy, cz - rz])
    faces = []
    for j in range(n_lon):
        jn = (j + 1) % n_lon
        faces.append([0, 1 + j, 1 + jn])
    for i in range(n_lat - 2):
        r0, r1 = 1 + i * n_lon, 1 + (i + 1) * n_lon
        for j in range(n_lon):
            jn = (j + 1) % n_lon
            faces.append([r0 + j, r1 + j, r1 + jn])
            faces.append([r0 + j, r1 + jn, r0 + jn])
    last = 1 + (n_lat - 2) * n_lon
    for j in range(n_lon):
        jn = (j + 1) % n_lon
        faces.append([last + j, bot, last + jn])
    return ensure_outward(np.array(verts), np.array(faces, dtype=np.int32))


def tube_along_curve(pts, radii, n_seg=14, closed=False, cap_ends=True):
    pts = np.asarray(pts, dtype=float)
    M = len(pts)
    if np.ndim(radii) == 0:
        r_arr = np.full((M, 2), float(radii))
    elif np.ndim(radii) == 1 and len(radii) == 2 and M != 2:
        r_arr = np.tile(np.asarray(radii, dtype=float), (M, 1))
    elif np.ndim(radii) == 1:
        r_arr = np.column_stack([radii, radii])
    else:
        r_arr = np.asarray(radii, dtype=float)
    T = np.zeros_like(pts)
    for i in range(M):
        if closed:
            t = pts[(i + 1) % M] - pts[(i - 1) % M]
        elif i == 0:
            t = pts[1] - pts[0]
        elif i == M - 1:
            t = pts[-1] - pts[-2]
        else:
            t = pts[i + 1] - pts[i - 1]
        T[i] = t / max(np.linalg.norm(t), 1e-12)
    ref = np.array([0.0, 1.0, 0.0]) if abs(T[0, 1]) < 0.8 else np.array([0.0, 0.0, 1.0])
    N = np.cross(T[0], ref)
    N /= max(np.linalg.norm(N), 1e-12)
    B = np.cross(T[0], N)
    verts = []
    for i in range(M):
        if i > 0:
            v = N - np.dot(N, T[i]) * T[i]
            ln = np.linalg.norm(v)
            if ln > 1e-8:
                N = v / ln
            B = np.cross(T[i], N)
        rx, ry = r_arr[i]
        for j in range(n_seg):
            ang = 2.0 * math.pi * j / n_seg
            verts.append(pts[i] + rx * math.cos(ang) * N + ry * math.sin(ang) * B)
    faces = []
    n_rings = M if closed else M - 1
    for i in range(n_rings):
        r0, r1 = i * n_seg, ((i + 1) % M) * n_seg
        for j in range(n_seg):
            jn = (j + 1) % n_seg
            faces.append([r0 + j, r1 + j, r1 + jn])
            faces.append([r0 + j, r1 + jn, r0 + jn])
    if not closed and cap_ends:
        c0 = len(verts)
        verts.append(pts[0])
        c1 = len(verts)
        verts.append(pts[-1])
        for j in range(n_seg):
            jn = (j + 1) % n_seg
            faces.append([c0, jn, j])
            rl = (M - 1) * n_seg
            faces.append([c1, rl + j, rl + jn])
    return ensure_outward(np.array(verts), np.array(faces, dtype=np.int32))


def close_thick_patch(V, F, out_off, in_off, n_smooth=2):
    """Thicken an open triangle patch into a smooth closed solid manifold along vertex normals."""
    V = np.asarray(V, dtype=float)
    F = np.asarray(F, dtype=np.int32)
    N = compute_vertex_normals(V, F)
    oo = np.full(len(V), float(out_off)) if np.ndim(out_off) == 0 else np.asarray(out_off, dtype=float).copy()
    io = np.full(len(V), float(in_off)) if np.ndim(in_off) == 0 else np.asarray(in_off, dtype=float).copy()
    V_out = V + N * oo[:, None]
    V_in = V - N * io[:, None]
    if n_smooth > 0:
        V_out = taubin_smooth(V_out, F, iters=n_smooth)
    edge_cnt = Counter()
    edge_dir = {}
    for a, b, c in F:
        for u, v in ((a, b), (b, c), (c, a)):
            k = (min(u, v), max(u, v))
            edge_cnt[k] += 1
            edge_dir[k] = (u, v)
    b_edges = [edge_dir[k] for k, cnt in edge_cnt.items() if cnt == 1]
    n = len(V)
    all_V = np.vstack([V_out, V_in])
    F_side = []
    for u, v in b_edges:
        F_side.append([u, u + n, v + n])
        F_side.append([u, v + n, v])
    all_F = np.vstack([F, F[:, [0, 2, 1]] + n] + ([np.array(F_side, dtype=np.int32)] if F_side else []))
    return ensure_outward(all_V, all_F)


def closed_grid_sheet(outer_grid, inner_grid):
    """Build a closed watertight solid from two matching (nu, nv, 3) grids."""
    nu, nv, _ = outer_grid.shape
    N = nu * nv
    V = np.vstack([outer_grid.reshape(-1, 3), inner_grid.reshape(-1, 3)])

    def idx(i, j, back=False):
        return (N if back else 0) + i * nv + j

    F = []
    for i in range(nu - 1):
        for j in range(nv - 1):
            F.append([idx(i, j), idx(i + 1, j), idx(i + 1, j + 1)])
            F.append([idx(i, j), idx(i + 1, j + 1), idx(i, j + 1)])
            F.append([idx(i, j, True), idx(i + 1, j + 1, True), idx(i + 1, j, True)])
            F.append([idx(i, j, True), idx(i, j + 1, True), idx(i + 1, j + 1, True)])
    for j in range(nv - 1):
        F.append([idx(0, j), idx(0, j + 1), idx(0, j + 1, True)])
        F.append([idx(0, j), idx(0, j + 1, True), idx(0, j, True)])
        F.append([idx(nu - 1, j), idx(nu - 1, j + 1, True), idx(nu - 1, j + 1)])
        F.append([idx(nu - 1, j), idx(nu - 1, j, True), idx(nu - 1, j + 1, True)])
    for i in range(nu - 1):
        F.append([idx(i, 0), idx(i, 0, True), idx(i + 1, 0, True)])
        F.append([idx(i, 0), idx(i + 1, 0, True), idx(i + 1, 0)])
        F.append([idx(i, nv - 1), idx(i + 1, nv - 1, True), idx(i, nv - 1, True)])
        F.append([idx(i, nv - 1), idx(i + 1, nv - 1), idx(i + 1, nv - 1, True)])
    return ensure_outward(V, np.array(F, dtype=np.int32))


def _estimate_nose_pullback(p, canon468):
    """Estimate natural nose-tip pullback from the landmark mesh itself (zero manual per-person table!)."""
    tip_out = float(0.5 * (p[129, 1] + p[358, 1]) - p[1, 1])
    canon_out = float(0.5 * (canon468[129, 1] + canon468[358, 1]) - canon468[1, 1])
    excess = max(-0.10, min(0.28, tip_out - canon_out))
    # Remove MediaPipe's slightly forward-exaggerated front-view tip while keeping real variation
    return float(np.clip(0.22 + 0.55 * excess, 0.14, 0.36))


def neutralize_and_refine_face(pts478, canon468, blendshapes=None, smile_ratio=0.0, sym_blend=0.28):
    """Refine 468 face landmarks:
    - Blendshape-driven mouth neutralization (`jawOpen` + `mouthSmileLeft/Right`) smoothly closing
      wide open smiles into calm, natural sculpted closed lips (keeping calm/stern mouths untouched).
    - Natural nose-tip pullback + gentle relaxation eliminating grazing tip pinch highlights.
    - Subtle eye socket framing + natural brow ridge & vermilion lip pillow sculpting.
    """
    p = pts478[:468].copy().astype(float)
    tree = cKDTree(canon468)
    mirror_idx = tree.query(canon468 * np.array([-1.0, 1.0, 1.0]))[1]
    if sym_blend > 0:
        pm = p[mirror_idx] * np.array([-1.0, 1.0, 1.0])
        p = (1.0 - sym_blend) * p + sym_blend * pm

    bs = blendshapes or {}
    smile_bs = 0.5 * (float(bs.get("mouthSmileLeft", 0.0)) + float(bs.get("mouthSmileRight", 0.0)))
    jaw_open = float(bs.get("jawOpen", 0.0))
    cheek_sq = 0.5 * (float(bs.get("cheekSquintLeft", 0.0)) + float(bs.get("cheekSquintRight", 0.0)))

    # Calm/stern expressions (e.g. fetterman-1: smile=0.04, jaw=0.00, gap=-0.005;
    # frost-2: smile=0.56, jaw=0.00, gap=0.034) remain completely untouched!
    orig_u_in_13 = p[13].copy()
    orig_l_in_14 = p[14].copy()
    inner_gap_mm = float(p[13, 2] - p[14, 2])
    mouth_w = float(max(0.5, abs(p[291, 0] - p[61, 0])))
    gap_ratio = max(float(smile_ratio), max(0.0, inner_gap_mm) / mouth_w)

    # Trigger blendshape neutralization proportionally to actual parting, jawOpen, and wide smile
    expr_drive = max(
        jaw_open * 2.2,
        max(0.0, smile_bs - 0.62) * 2.4,
        max(0.0, inner_gap_mm - 0.05) * 4.5,
        max(0.0, gap_ratio - 0.03) * 6.5,
    )
    if inner_gap_mm > 0.06 and expr_drive > 0.08:
        close_t = float(np.clip(expr_drive, 0.0, 1.0))

        # Preserve each person's natural vermilion height per column (center -> corner)
        u_heights = np.array([max(0.16, p[uo, 2] - p[ui, 2]) for uo, ui in zip(UPPER_LIP_OUTER[1:-1], UPPER_LIP_INNER[1:-1])])
        l_heights = np.array([max(0.18, p[li, 2] - p[lo, 2]) for lo, li in zip(LOWER_LIP_OUTER[1:-1], LOWER_LIP_INNER[1:-1])])
        lip_restore = 1.0 + 0.12 * close_t * min(1.0, smile_bs)
        u_heights = np.clip(u_heights * lip_restore, 0.16, 0.42)
        l_heights = np.clip(l_heights * lip_restore, 0.18, 0.56)

        # Snapshot outer lip Y per column BEFORE moving anything so corners NEVER rip forward!
        u_out_y = np.array([p[uo, 1] for uo in UPPER_LIP_OUTER[1:-1]])
        l_out_y = np.array([p[lo, 1] for lo in LOWER_LIP_OUTER[1:-1]])

        # Calm resting lip parting curve anchored slightly closer to upper lip (jaw closes upward!)
        mid_z_center = 0.60 * float(orig_u_in_13[2]) + 0.40 * float(orig_l_in_14[2])
        corner_z_avg = 0.5 * (float(p[61, 2]) + float(p[291, 2]))
        # Gently relax pulled-up smiling corners toward calm neutral height
        corner_drop = close_t * min(0.14, max(0.0, corner_z_avg - (mid_z_center - 0.08)))
        for ci in (61, 291, 78, 308, 62, 292):
            p[ci, 2] -= corner_drop
        # Also nudge corner width subtly inward on wide toothy grins
        corner_in = close_t * min(0.12, max(0.0, smile_bs - 0.55) * 0.25)
        for ci, sgn in ((61, 1.0), (291, -1.0)):
            p[ci, 0] += sgn * corner_in

        # Per-column closure matching natural frost-2 / fetterman-1 anatomy:
        #   dy(upper_in - upper_out) ≈ +0.25 mm, dy(lower_in - lower_out) ≈ +0.13 mm, gap ≈ 0.025 mm
        n_cols = len(UPPER_LIP_INNER) - 2
        for k in range(n_cols):
            u_in = UPPER_LIP_INNER[1 + k]
            l_in = LOWER_LIP_INNER[1 + k]
            u_out = UPPER_LIP_OUTER[1 + k]
            l_out = LOWER_LIP_OUTER[1 + k]
            # Column neutral centerline Z blending center lip line smoothly into relaxed corners
            col_mid_z = 0.62 * float(p[u_in, 2]) + 0.38 * float(p[l_in, 2])
            target_u_z = col_mid_z + 0.014
            target_l_z = col_mid_z - 0.014
            # Per-column natural depth offset relative to THIS column's own outer lip Y!
            target_u_y = u_out_y[k] + 0.24
            target_l_y = l_out_y[k] + 0.13

            p[u_in, 2] += close_t * (target_u_z - p[u_in, 2])
            p[l_in, 2] += close_t * (target_l_z - p[l_in, 2])
            p[u_in, 1] += close_t * (target_u_y - p[u_in, 1])
            p[l_in, 1] += close_t * (target_l_y - p[l_in, 1])

            # Seat outer vermilion borders smoothly from the closed inner lip line
            tgt_uo_z = p[u_in, 2] + u_heights[k]
            tgt_lo_z = p[l_in, 2] - l_heights[k]
            p[u_out, 2] += close_t * (tgt_uo_z - p[u_out, 2])
            p[l_out, 2] += close_t * (tgt_lo_z - p[l_out, 2])

        # Also seat corner-bridge inner verts (62, 292, 78, 308) gently right on the closed corner line
        for ci, c_out in ((78, 61), (62, 61), (308, 291), (292, 291)):
            p[ci, 2] = p[ci, 2] + close_t * (p[c_out, 2] - p[ci, 2])
            p[ci, 1] = p[ci, 1] + close_t * ((p[c_out, 1] + 0.09) - p[ci, 1])

        # Lift lower jaw/chin smoothly matching the upward shift of lower lip 14!
        jaw_lift = close_t * max(0.0, float(p[14, 2] - orig_l_in_14[2]))
        if jaw_lift > 0.01:
            z_lip_bot = float(p[17, 2]) + 0.25
            for i in range(468):
                if p[i, 2] < z_lip_bot:
                    wc = min(1.0, (z_lip_bot - p[i, 2]) / 2.2)
                    p[i, 2] += jaw_lift * wc
                    p[i, 1] -= jaw_lift * 0.10 * wc

        # Soften raised smiling cheeks slightly (cheekSquint / wide smile)
        sq_relax = close_t * min(0.09, max(cheek_sq, smile_bs * 0.45) * 0.10)
        if sq_relax > 0.01:
            for ci in (50, 280, 205, 425, 118, 347, 101, 330):
                p[ci, 2] -= sq_relax
                p[ci, 1] += sq_relax * 0.30

        # Smooth ONLY the outer lip pillows + perioral ring (keeping inner crease sealed tight!)
        outer_lip_smooth = sorted(set(UPPER_LIP_OUTER + LOWER_LIP_OUTER))
        lip_mask = np.zeros(468)
        for idx in outer_lip_smooth:
            lip_mask[idx] = 0.48
        for idx in (164, 165, 167, 391, 393, 18, 200, 83, 313, 182, 406):
            lip_mask[idx] = 0.30
        p = taubin_smooth(p, CANON_FACES, iters=3, lam=0.40, mu=-0.38, mask=lip_mask)

        # Guarantee inner lip stays cleanly closed (<=0.03 mm seam) and smoothly recessed behind vermilion
        for k in range(n_cols):
            u_in = UPPER_LIP_INNER[1 + k]
            l_in = LOWER_LIP_INNER[1 + k]
            mid_z = 0.5 * (p[u_in, 2] + p[l_in, 2])
            p[u_in, 2] = mid_z + 0.013
            p[l_in, 2] = mid_z - 0.013
            # Keep inner edge gently tucked behind outer lip surface per column
            u_out_y_now = float(p[UPPER_LIP_OUTER[1 + k], 1])
            l_out_y_now = float(p[LOWER_LIP_OUTER[1 + k], 1])
            p[u_in, 1] = u_out_y_now + 0.24
            p[l_in, 1] = l_out_y_now + 0.14

    # Natural nose pullback + gentle eye socket recess
    nose_tip = p[1].copy()
    pull_back = _estimate_nose_pullback(p, canon468)
    for i in range(468):
        dn = math.hypot((p[i, 0] - nose_tip[0]) * 1.1, (p[i, 2] - (nose_tip[2] + 0.25)) * 0.72)
        if dn < 1.15:
            w = math.cos(0.5 * math.pi * dn / 1.15) ** 2
            p[i, 1] += pull_back * w
        dt = math.hypot(p[i, 0] - nose_tip[0], p[i, 2] - nose_tip[2])
        if dt < 0.75:
            wt = math.cos(0.5 * math.pi * dt / 0.75) ** 2
            p[i, 2] += 0.07 * wt
            p[i, 1] += 0.05 * wt
        # Eye socket recess
        for ec in (pts478[468], pts478[473]):
            de = math.hypot((p[i, 0] - ec[0]) * 0.85, (p[i, 2] - ec[2]) * 1.4)
            if de < 0.72:
                p[i, 1] += 0.10 * (math.cos(0.5 * math.pi * de / 0.72) ** 2)

    # Wave 3 fix: gentle nose-tip relaxation eliminating the tiny bead/pinch highlight in side view
    tip_mask = np.zeros(468)
    for i in range(468):
        dt = math.hypot(p[i, 0] - p[1, 0], p[i, 2] - p[1, 2])
        if dt < 0.85:
            tip_mask[i] = 0.65 * (math.cos(0.5 * math.pi * dt / 0.85) ** 2)
    p = taubin_smooth(p, CANON_FACES, iters=3, lam=0.45, mu=-0.32, mask=tip_mask)

    # Subtle brow ridge & sculpted natural lip pillows (readable even in 1-color U1 skin!)
    for idx in [63, 105, 66, 107, 9, 336, 296, 334, 293]:
        p[idx, 1] -= 0.05
    for idx in [0, 37, 267, 39, 269, 40, 270]:
        p[idx, 1] -= 0.085
    for idx in [17, 84, 314, 181, 405]:
        p[idx, 1] -= 0.105
    return p


def build_head_and_neck(pts478, canon468, traits, blendshapes=None):
    """Build true anatomical human head fused seamlessly to a natural rounded cranium ellipsoid,
    sturdy submental-blended neck, and durable sculpted helix/concha ears (>=0.80 mm rims)."""
    face_V = neutralize_and_refine_face(
        pts478,
        canon468,
        blendshapes=blendshapes,
        smile_ratio=traits.get("smile_ratio", 0.0),
    )
    face_F = CANON_FACES.copy()

    face_w = float(face_V[454, 0] - face_V[234, 0])
    face_h = float(face_V[10, 2] - face_V[152, 2])
    # Smooth continuous femininity blend (no cliff at 0.50; age does NOT drive 3D geometry!)
    if "femininity" in traits and traits["femininity"] is not None:
        fem = float(np.clip(traits["femininity"], 0.0, 1.0))
    else:
        fem = 1.0 if traits.get("gender") == "woman" else 0.0

    temple_y = 0.5 * (float(face_V[127, 1]) + float(face_V[356, 1]))
    top_z = float(face_V[10, 2])
    chin_z = float(face_V[152, 2])

    # True anatomical human cranium ellipsoid
    skull_c = np.array([0.0, temple_y + 0.52, chin_z + 0.64 * face_h])
    skull_rx = 0.525 * face_w * (1.01 - 0.03 * fem)
    skull_ry = 0.59 * face_w
    skull_rz = 0.60 * face_h
    crown_z = skull_c[2] + skull_rz

    b_pts = face_V[FACE_OVAL_ORDER]
    M = len(FACE_OVAL_ORDER)
    pole_dir = np.array([0.0, 1.0, 0.12])
    pole_dir /= np.linalg.norm(pole_dir)
    pole = skull_c + pole_dir * np.array([skull_rx, skull_ry, skull_rz])

    def skull_point_on_dir(d):
        d = np.asarray(d, dtype=float)
        dn = d / max(np.linalg.norm(d), 1e-12)
        x, y, z = dn
        scale_r = 1.0
        if z > 0.15 and y > 0:
            scale_r += 0.045 * math.sin(math.pi * min(1.0, z)) * min(1.0, y)
        if y > 0.5 and -0.35 < z < 0.35:
            scale_r += 0.03 * (y - 0.5) * math.cos(z * math.pi / 0.7)
        if z < -0.45 and y < 0.3:
            scale_r -= 0.08 * ((-z - 0.45) / 0.55)
        return skull_c + dn * np.array([skull_rx, skull_ry, skull_rz]) * scale_r

    n_rings = 14
    all_V = list(face_V)
    ring_indices = [list(FACE_OVAL_ORDER)]
    for ri in range(1, n_rings):
        t = ri / n_rings
        ring = []
        for j in range(M):
            bp = b_pts[j]
            d0 = bp - skull_c
            d0_n = d0 / max(np.linalg.norm(d0), 1e-12)
            dot = max(-0.999, min(0.999, float(np.dot(d0_n, pole_dir))))
            omega = math.acos(dot)
            if omega < 1e-4:
                d_t = pole_dir
            else:
                so = math.sin(omega)
                d_t = (math.sin((1.0 - t) * omega) / so) * d0_n + (math.sin(t * omega) / so) * pole_dir
            ep = skull_point_on_dir(d_t)
            r_b = float(np.linalg.norm((bp - skull_c) / np.array([skull_rx, skull_ry, skull_rz])))
            r_blend = r_b * (1.0 - smoothstep(0.0, 0.35, t)) + 1.0 * smoothstep(0.0, 0.35, t)
            all_V.append((skull_c + (ep - skull_c) * r_blend).tolist())
            ring.append(len(all_V) - 1)
        ring_indices.append(ring)

    pole_idx = len(all_V)
    all_V.append(pole.tolist())

    all_F = list(face_F)
    for ri in range(len(ring_indices) - 1):
        r0, r1 = ring_indices[ri], ring_indices[ri + 1]
        for j in range(M):
            jn = (j + 1) % M
            all_F.append([r0[j], r1[j], r1[jn]])
            all_F.append([r0[j], r1[jn], r0[jn]])
    rl = ring_indices[-1]
    for j in range(M):
        jn = (j + 1) % M
        all_F.append([rl[j], pole_idx, rl[jn]])

    head_V = np.array(all_V, dtype=float)
    head_F = np.array(all_F, dtype=np.int32)
    v0, v1, v2 = head_V[head_F[len(face_F)]]
    if np.dot(np.cross(v1 - v0, v2 - v0), (v0 + v1 + v2) / 3.0 - skull_c) < 0:
        head_F = np.vstack([face_F, head_F[len(face_F) :][:, [0, 2, 1]]])

    smooth_w = np.zeros(len(head_V))
    smooth_w[468:] = 1.0
    for idx in FACE_OVAL_ORDER:
        smooth_w[idx] = 0.25
    head_V = taubin_smooth(head_V, head_F, iters=8, lam=0.45, mu=-0.46, mask=smooth_w)
    head_V, head_F = ensure_outward(head_V, head_F)

    # Sturdy submental-blended neck extending ~3.2 mm below chin_z
    neck_rx = (0.295 - 0.030 * fem) * face_w
    neck_ry = neck_rx * 1.12
    neck_cy_base = skull_c[1] - 0.15
    neck_z_top = chin_z + 2.85
    neck_z_bot = chin_z - 3.30

    n_nseg, n_nrings = 32, 14
    nv = []
    for ri in range(n_nrings + 1):
        u = ri / n_nrings
        z = neck_z_bot + u * (neck_z_top - neck_z_bot)
        flare_bot = 0.16 * ((1.0 - u) ** 2.0)
        flare_top = 0.34 * smoothstep(0.45, 1.0, u)
        rx = neck_rx * (1.0 + flare_bot + flare_top * 0.85)
        ry = neck_ry * (1.0 + flare_bot * 0.9 + flare_top * 1.15)
        cy = neck_cy_base + 0.35 * (1.0 - u) + 0.25 * smoothstep(0.5, 1.0, u)
        for j in range(n_nseg):
            ang = 2.0 * math.pi * j / n_nseg
            ca, sa = math.cos(ang), math.sin(ang)
            y_off = ry * sa
            if sa < 0:
                submental = 0.32 * smoothstep(0.55, 0.95, u) * (-sa)
                y_off *= 0.94 + submental
            nv.append([rx * ca, cy + y_off, z])
    c_bot = len(nv)
    nv.append([0.0, neck_cy_base + 0.35, neck_z_bot])
    c_top = len(nv)
    nv.append([0.0, neck_cy_base + 0.25, neck_z_top])
    nf = []
    for ri in range(n_nrings):
        r0, r1 = ri * n_nseg, (ri + 1) * n_nseg
        for j in range(n_nseg):
            jn = (j + 1) % n_nseg
            nf.append([r0 + j, r0 + jn, r1 + jn])
            nf.append([r0 + j, r1 + jn, r1 + j])
    for j in range(n_nseg):
        jn = (j + 1) % n_nseg
        nf.append([c_bot, jn, j])
        rt = n_nrings * n_nseg
        nf.append([c_top, rt + j, rt + jn])
    neck_V, neck_F = ensure_outward(np.array(nv), np.array(nf, dtype=np.int32))

    # Toy-safe sculpted anatomical ears (outer helix rim >= 0.96 mm thick, concha >= 0.78 mm!)
    ear_parts = []
    ear_z = 0.5 * (face_V[33, 2] + face_V[2, 2]) - 0.02
    ear_y = temple_y + 0.48
    ear_h = (0.34 - 0.03 * fem) * face_h * 0.5
    ear_w = ear_h * 0.60
    ear_t = 0.54
    for side in (-1.0, 1.0):
        ex = side * (face_w * 0.5 + 0.04)
        ev, ef = uv_sphere([0, 0, 0], [ear_t, ear_w, ear_h], n_lat=20, n_lon=28)
        for i in range(len(ev)):
            x, y, z = ev[i]
            zn, yn, xn = z / ear_h, y / ear_w, x / ear_t
            y *= 1.0 + 0.16 * zn - 0.14 * (zn ** 2)
            y += 0.20 * zn
            if side * xn > 0.08:
                rad = math.hypot((yn + 0.10) * 1.15, (zn + 0.04) * 0.96)
                if rad < 0.68:
                    # Shallow concha recess keeping full ear thickness >= 0.80 mm
                    x -= side * 0.22 * (math.cos(0.5 * math.pi * rad / 0.68) ** 1.4)
                elif rad < 0.96:
                    x += side * 0.09 * math.sin(math.pi * (rad - 0.68) / 0.28)
            ev[i] = [x, y, z]
        ang = -side * 0.36
        ca, sa = math.cos(ang), math.sin(ang)
        ev_rot = np.column_stack(
            [ev[:, 0] * ca - ev[:, 1] * sa, ev[:, 0] * sa + ev[:, 1] * ca, ev[:, 2]]
        )
        ev_rot += np.array([ex, ear_y, ear_z])
        ear_parts.append(ensure_outward(ev_rot, ef))

    head_sub_V, head_sub_F = loop_subdivide(head_V, head_F)
    skin_parts = [(head_sub_V, head_sub_F), (neck_V, neck_F)] + ear_parts

    info = {
        "face_V": face_V,
        "head_V": head_V,
        "head_F": head_F,
        "skull_c": skull_c,
        "skull_rx": skull_rx,
        "skull_ry": skull_ry,
        "skull_rz": skull_rz,
        "crown_z": crown_z,
        "temple_y": temple_y,
        "top_z": top_z,
        "chin_z": chin_z,
        "face_w": face_w,
        "face_h": face_h,
        "ear_z": ear_z,
        "ear_y": ear_y,
        "ear_h": ear_h,
        "fem": fem,
    }
    return skin_parts, info


def build_eyes(pts478, face_V):
    """Calm, lifelike eyes with ~20% larger dark irises tucked subtly under the upper eyelid."""
    whites, darks = [], []
    eye_specs = [
        (pts478[468], 33, 133, 159, 145),
        (pts478[473], 362, 263, 386, 374),
    ]
    for iris_c, i_out, i_in, i_up, i_lo in eye_specs:
        p_out, p_in = face_V[i_out], face_V[i_in]
        p_up, p_lo = face_V[i_up], face_V[i_lo]
        eye_w = float(np.linalg.norm(p_out - p_in))
        eye_h = float(np.linalg.norm(p_up - p_lo))
        cx = 0.5 * (p_out[0] + p_in[0])
        cz = 0.5 * (p_up[2] + p_lo[2])
        lid_y = 0.5 * (p_up[1] + p_lo[1])

        r_x = max(0.32, eye_w * 0.44)
        r_y = r_x * 0.72
        # Slightly calmer vertical sclera height so upper lid drapes warmly
        r_z = max(0.24, min(eye_h * 0.58, r_x * 0.72))
        cy = lid_y + r_y * 0.56
        whites.append(uv_sphere([cx, cy, cz], [r_x, r_y, r_z], n_lat=14, n_lon=20))

        # Wave 3 fix: enlarge dark iris ~20% (0.21 -> 0.255 of eye width) and tuck top edge under upper lid
        ix = float(np.clip(iris_c[0], cx - eye_w * 0.05, cx + eye_w * 0.05))
        r_iris = max(0.22, min(eye_w * 0.255, r_z * 0.90))
        iz = cz + r_iris * 0.14  # shift subtly upward so upper eyelid naturally overlaps top of iris
        iy = (cy - r_y) + 0.032
        darks.append(uv_sphere([ix, iy, iz], [r_iris, r_iris * 0.36, r_iris * 0.95], n_lat=14, n_lon=20))
    return merge_meshes(whites), merge_meshes(darks)


def build_brows(face_V, fem):
    parts = []
    thickness = 0.16 - 0.045 * fem
    depth = 0.14
    for idxs in (BROW_R, BROW_L):
        pts = face_V[idxs].copy()
        pts[:, 1] -= 0.03
        t_orig = np.linspace(0, 1, len(pts))
        t_new = np.linspace(0, 1, 17)
        dense = np.column_stack([np.interp(t_new, t_orig, pts[:, k]) for k in range(3)])
        radii = []
        for t in t_new:
            env = math.sin(math.pi * (0.06 + 0.88 * t)) ** 0.65
            radii.append([depth, thickness * (0.48 + 0.58 * env)])
        parts.append(tube_along_curve(dense, np.array(radii), n_seg=12, cap_ends=True))
    return merge_meshes(parts)


def build_lips(face_V, fem):
    """Separate sculpted vermilion lip body for `--full-color` mode only."""
    lip_set = set(UPPER_LIP_OUTER + UPPER_LIP_INNER + LOWER_LIP_OUTER + LOWER_LIP_INNER)
    sel_F = [f for f in CANON_FACES if f[0] in lip_set and f[1] in lip_set and f[2] in lip_set]
    if not sel_F:
        return np.zeros((0, 3)), np.zeros((0, 3), dtype=np.int32)
    used = sorted(set(v for f in sel_F for v in f))
    remap = {v: i for i, v in enumerate(used)}
    sub_V = face_V[used].copy()
    sub_F = np.array([[remap[v] for v in f] for f in sel_F], dtype=np.int32)
    sub_V, sub_F = loop_subdivide(sub_V, sub_F, boundary_fixed=False)
    return close_thick_patch(sub_V, sub_F, out_off=0.04 + 0.015 * fem, in_off=0.14, n_smooth=3)


def skull_shell_cap(info, thickness_fn, nu=44, nv=64, wave_amp=0.0, wave_freq=6.0, curl_amp=0.0):
    """Closed watertight parametric hair shell emerging tangentially from the scalp (zero dark border!)."""
    sc = info["skull_c"]
    rx, ry, rz = info["skull_rx"], info["skull_ry"], info["skull_rz"]
    outer = np.zeros((nu, nv, 3))
    for i in range(nu):
        phi = 0.015 + (math.pi - 0.03) * (i / (nu - 1))
        sp, cp = math.sin(phi), math.cos(phi)
        for j in range(nv):
            th = -math.pi + 2.0 * math.pi * (j / nv)
            dx = sp * math.sin(th)
            dy = sp * math.cos(th)
            dz = cp
            p_base = sc + np.array([dx * rx, dy * ry, dz * rz])
            t_val = max(0.0, float(thickness_fn(p_base, dx, dy, dz, phi, th)))
            n = np.array([dx / rx, dy / ry, dz / rz])
            n /= max(np.linalg.norm(n), 1e-12)
            w = 0.0
            if t_val > 0.02:
                fade = smoothstep(0.05, 0.35, t_val)
                if wave_amp > 0:
                    w += wave_amp * (
                        0.55 * math.sin(wave_freq * th + 3.2 * phi) * math.cos(wave_freq * 0.8 * phi)
                        + 0.45 * math.sin(wave_freq * 1.7 * th - 5.0 * phi)
                    ) * fade
                if curl_amp > 0:
                    # High-frequency sculpted isotropic curl coils / puffs for curly & afro hair!
                    c1 = abs(math.sin(14.0 * dx * 2.2 + 9.0 * dy * 1.4)) * abs(math.cos(13.0 * dz * 2.1 - 7.0 * dx * 1.8))
                    c2 = 0.5 + 0.5 * math.sin(24.0 * th * max(0.25, sp) + 18.0 * phi) * math.cos(21.0 * phi - 16.0 * th * max(0.25, sp))
                    w += curl_amp * (0.62 * c1 + 0.38 * c2 - 0.30) * fade
            bury = -1.60 if (dy < -0.15 and p_base[2] < info["top_z"] - 0.2) else -0.26
            if dy < -0.05 and t_val <= 0.01:
                front_w = smoothstep(-0.05, -0.25, dy) * smoothstep(info["top_z"] - 0.05, info["top_z"] - 0.65, p_base[2])
                bury = -0.26 - 1.34 * front_w
            off_out = bury + (t_val + w - bury) * smoothstep(0.0, 0.22, t_val)
            outer[i, j] = p_base + n * off_out

    verts = [outer[0].mean(axis=0)]
    for i in range(nu):
        for j in range(nv):
            verts.append(outer[i, j])
    bot_idx = len(verts)
    verts.append(outer[-1].mean(axis=0))

    def v_id(i, j):
        return 1 + i * nv + (j % nv)

    F = []
    for j in range(nv):
        jn = (j + 1) % nv
        F.append([0, v_id(0, jn), v_id(0, j)])
    for i in range(nu - 1):
        for j in range(nv):
            jn = (j + 1) % nv
            F.append([v_id(i, j), v_id(i, jn), v_id(i + 1, jn)])
            F.append([v_id(i, j), v_id(i + 1, jn), v_id(i + 1, j)])
    for j in range(nv):
        jn = (j + 1) % nv
        F.append([bot_idx, v_id(nu - 1, j), v_id(nu - 1, jn)])
    return ensure_outward(np.array(verts, dtype=float), np.array(F, dtype=np.int32))


def build_draped_curtain(info, style="long"):
    """Continuous smooth sculpted hair curtain wrapping behind temples & ears."""
    sc = info["skull_c"]
    rx, ry = info["skull_rx"], info["skull_ry"]
    ear_z = info["ear_z"]

    is_long = style == "long"
    z_bottom = info["chin_z"] - 3.30 if is_long else (ear_z - 2.95)
    nu = 34 if is_long else 28
    nv = 52
    th_max = 1.98 if is_long else 1.90

    outer = np.zeros((nu, nv, 3))
    inner = np.zeros((nu, nv, 3))
    for i in range(nu):
        u = i / (nu - 1)
        for j in range(nv):
            v = j / (nv - 1)
            th = -th_max + 2.0 * th_max * v
            abs_th = abs(th) / th_max
            st, ct = math.sin(th), math.cos(th)

            z_start = info["crown_z"] - 1.72 - 1.55 * (abs_th ** 1.45)
            hem_curve = (0.75 if is_long else 1.05) * (abs_th ** 2.2)
            z = z_start * (1.0 - u) + (z_bottom + hem_curve) * u

            top_tuck = 0.72 + 0.31 * smoothstep(0.0, 0.45, u)
            edge_tuck = smoothstep(0.62, 1.0, abs_th)
            if is_long:
                flare = 0.14 * smoothstep(0.24, 0.80, u) + 0.06 * math.sin(math.pi * u)
                wave = 0.20 * math.sin(u * 6.8 + abs_th * 2.2) * smoothstep(0.22, 0.72, u)
                strand_ripple = 0.11 * math.sin(th * 9.5 + u * 4.5) * smoothstep(0.16, 0.55, u)
            else:
                flare = 0.16 * math.sin(math.pi * smoothstep(0.06, 0.96, u)) - 0.16 * (u ** 2.4)
                wave = 0.06 * math.sin(u * 4.5)
                strand_ripple = 0.06 * math.sin(th * 8.0)

            rad_x = (rx + 0.38) * (top_tuck + flare * 0.65) + wave * 0.35 + strand_ripple
            rad_y = (ry + 0.38) * (top_tuck + flare * 0.52) + wave * 0.55 + strand_ripple

            front_tuck = 0.90 * edge_tuck * (1.0 - 0.60 * smoothstep(0.26, 0.85, u))
            px = sc[0] + (rad_x - front_tuck * 0.72) * st
            py = sc[1] + (rad_y - front_tuck * 0.50) * ct
            if abs_th > 0.65 and u > 0.4:
                px *= 1.0 - 0.05 * edge_tuck * smoothstep(0.4, 1.0, u)
            if ct > 0 and u > 0.45:
                py -= (0.42 if is_long else 0.75) * ct * smoothstep(0.45, 1.0, u)

            thick = (0.76 if is_long else 0.68) * (0.45 + 0.55 * smoothstep(0.05, 0.35, u))
            thick *= 1.0 - 0.50 * edge_tuck
            thick *= 1.0 - 0.35 * smoothstep(0.82, 1.0, u)
            thick = max(0.24, thick)

            out_dir = np.array([st, ct, 0.0])
            outer[i, j] = [px, py, z]
            inner[i, j] = [px - out_dir[0] * thick, py - out_dir[1] * thick, z]

    return closed_grid_sheet(outer, inner)


def build_hair(info, traits):
    raw_style = str(traits.get("hair", "none")).lower()
    hair_style = HAIR_STYLE_MAP.get(raw_style, "short")
    if hair_style == "none":
        return np.zeros((0, 3)), np.zeros((0, 3), dtype=np.int32)

    sc = info["skull_c"]
    top_z = info["top_z"]
    ear_z = info["ear_z"]
    face_w = info["face_w"]
    crown_z = info["crown_z"]
    parts = []

    if hair_style == "buzz":
        def fn(p, dx, dy, dz, phi, th):
            ax = abs(p[0]) / (0.5 * face_w)
            hl = top_z - 0.55 + 0.32 * (ax ** 1.8)
            front_cut = smoothstep(hl - 0.25, hl + 0.38, p[2]) if dy < -0.10 else 1.0
            low_cut = smoothstep(ear_z - 1.5, ear_z - 0.3, p[2]) if dy < 0.35 else smoothstep(ear_z - 2.6, ear_z - 1.4, p[2])
            return 0.22 * front_cut * low_cut

        parts.append(skull_shell_cap(info, fn, nu=40, nv=60, wave_amp=0.02, wave_freq=10.0))

    elif hair_style == "short":
        # Sleek natural cropped hair with gentle top lift and clean tapered sides/nape
        def fn(p, dx, dy, dz, phi, th):
            ax = p[0] / (0.5 * face_w)
            part_shift = 0.22 * math.tanh((ax + 0.28) * 2.0)
            hl = top_z - 0.48 - 0.14 * part_shift + 0.24 * (ax ** 2)
            front_m = smoothstep(hl - 0.32, hl + 0.42, p[2]) if dy < -0.04 else 1.0
            low_m = smoothstep(ear_z - 0.95, ear_z + 0.25, p[2]) if dy < 0.35 else smoothstep(ear_z - 2.45, ear_z - 1.15, p[2])
            top_v = 0.26 + 0.38 * smoothstep(top_z - 1.0, crown_z - 0.1, p[2])
            return top_v * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=44, nv=64, wave_amp=0.055, wave_freq=8.5))

    elif hair_style == "short_curly":
        def fn(p, dx, dy, dz, phi, th):
            ax = abs(p[0]) / (0.5 * face_w)
            hl = top_z - 0.50 + 0.28 * (ax ** 1.6)
            front_m = smoothstep(hl - 0.34, hl + 0.44, p[2]) if dy < -0.04 else 1.0
            low_m = smoothstep(ear_z - 0.90, ear_z + 0.25, p[2]) if dy < 0.35 else smoothstep(ear_z - 2.3, ear_z - 1.1, p[2])
            top_v = 0.28 + 0.88 * smoothstep(top_z - 1.2, crown_z - 0.1, p[2])
            return top_v * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=48, nv=72, wave_amp=0.10, wave_freq=11.0, curl_amp=0.18))

    elif hair_style == "receding":
        # Wave 3 fix: smooth receding brow arch (eliminates tiny center forehead notch!)
        def fn(p, dx, dy, dz, phi, th):
            ax = abs(p[0]) / (0.5 * face_w)
            # Smooth monotonic temple recession curve instead of a peaked center bump + side trough
            recede = 0.58 * smoothstep(0.28, 0.85, ax)
            hl = top_z + 0.04 + recede
            front_m = smoothstep(hl - 0.42, hl + 0.52, p[2]) if dy < 0.08 else 1.0
            low_m = smoothstep(ear_z - 0.75, ear_z + 0.35, p[2]) if dy < 0.40 else smoothstep(ear_z - 2.4, ear_z - 1.1, p[2])
            t_val = 0.26 + 0.16 * smoothstep(ear_z, crown_z, p[2])
            return t_val * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=44, nv=64, wave_amp=0.035, wave_freq=7.0))

    elif hair_style == "sides":
        # Wave 3 fix: taper rear pillow bulge cleanly downward toward the occiput/nape!
        def fn(p, dx, dy, dz, phi, th):
            front_m = smoothstep(0.06, 0.46, dy)
            top_limit = crown_z - 1.75 - 0.95 * smoothstep(0.0, 0.88, dy)
            top_m = 1.0 - smoothstep(top_limit - 1.25, top_limit + 0.35, p[2])
            low_m = smoothstep(ear_z - 2.35, ear_z - 0.40, p[2])
            # Taper thickness smoothly toward the back pole so zero white pillow bulges behind the occiput
            back_taper = 1.0 - 0.42 * smoothstep(0.35, 0.98, dy)
            side_hug = 0.22 + 0.14 * (1.0 - abs(dz)) * (1.0 - 0.35 * max(0.0, dy))
            return side_hug * back_taper * front_m * top_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=44, nv=64, wave_amp=0.045, wave_freq=9.5))

    elif hair_style == "curly":
        # Wave 3 fix: sculpted multi-octave curly surface texture & rounded puff volume!
        def fn(p, dx, dy, dz, phi, th):
            ax = abs(p[0]) / (0.5 * face_w)
            hl = top_z - 0.70 + 0.34 * (ax ** 1.5)
            front_m = smoothstep(hl - 0.35, hl + 0.40, p[2]) if dy < -0.04 else 1.0
            low_m = smoothstep(ear_z - 1.25, ear_z - 0.05, p[2]) if dy < 0.30 else smoothstep(ear_z - 2.7, ear_z - 1.4, p[2])
            vol = 0.72 + 1.32 * smoothstep(ear_z + 0.2, crown_z - 0.1, p[2])
            return vol * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=52, nv=78, wave_amp=0.09, wave_freq=10.5, curl_amp=0.34))

    elif hair_style == "bob":
        def fn(p, dx, dy, dz, phi, th):
            ax = p[0] / (0.5 * face_w)
            part_curve = 0.48 * math.tanh((ax + 0.32) * 2.2)
            arch = 0.35 * (ax ** 2)
            hl = top_z - 0.38 - 0.38 * part_curve + arch
            front_m = smoothstep(hl - 0.42, hl + 0.48, p[2]) if dy < -0.10 else 1.0
            low_m = smoothstep(ear_z - 0.9, ear_z + 0.2, p[2]) if dy < 0.18 else 1.0
            vol = 0.48 + 0.48 * smoothstep(ear_z, crown_z, p[2])
            return vol * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=44, nv=64, wave_amp=0.06, wave_freq=6.5))
        parts.append(build_draped_curtain(info, style="bob"))

    elif hair_style == "long":
        # Wave 3 fix: soften high pulled-back hairline with gentle side part & lower temple framing!
        def fn(p, dx, dy, dz, phi, th):
            ax = p[0] / (0.5 * face_w)
            abs_ax = abs(ax)
            # Soft off-center part curving gently down across outer temples (no flat horizontal bangs!)
            part_dip = 0.28 * math.tanh((ax - 0.16) * 2.3)
            temple_frame = -0.34 * smoothstep(0.42, 0.96, abs_ax)
            hl = top_z - 0.44 + 0.22 * (1.0 - smoothstep(0.0, 0.72, abs_ax)) + 0.20 * part_dip + temple_frame
            front_m = smoothstep(hl - 0.46, hl + 0.46, p[2]) if dy < -0.08 else 1.0
            low_m = smoothstep(ear_z - 1.25, ear_z + 0.15, p[2]) if dy < 0.15 else 1.0
            vol = 0.54 + 0.50 * smoothstep(ear_z, crown_z, p[2])
            return vol * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=46, nv=68, wave_amp=0.10, wave_freq=7.5))
        parts.append(build_draped_curtain(info, style="long"))

    elif hair_style == "bun":
        def fn(p, dx, dy, dz, phi, th):
            ax = abs(p[0]) / (0.5 * face_w)
            hl = top_z - 0.52 + 0.18 * (ax ** 1.8)
            front_m = smoothstep(hl - 0.36, hl + 0.42, p[2]) if dy < -0.06 else 1.0
            low_m = smoothstep(ear_z - 0.85, ear_z + 0.25, p[2]) if dy < 0.30 else smoothstep(ear_z - 1.8, ear_z - 0.7, p[2])
            vol = 0.28 + 0.22 * smoothstep(ear_z, crown_z, p[2])
            return vol * front_m * low_m

        parts.append(skull_shell_cap(info, fn, nu=44, nv=64, wave_amp=0.03, wave_freq=8.0))
        bun_r = 0.24 * face_w
        bun_c = [sc[0], sc[1] + info["skull_ry"] * 0.96, sc[2] + info["skull_rz"] * 0.26]
        parts.append(uv_sphere(bun_c, [bun_r * 1.05, bun_r * 0.95, bun_r * 0.92], n_lat=18, n_lon=24))

    return merge_meshes(parts)


def build_beard(face_V, info, traits):
    style = str(traits.get("beard", "none")).lower()
    if style == "none":
        return np.zeros((0, 3)), np.zeros((0, 3), dtype=np.int32)

    if style == "mustache":
        pts = np.array([
            face_V[61] + [-0.14, -0.05, 0.12],
            face_V[185] + [-0.04, -0.08, 0.23],
            face_V[39] + [0.0, -0.09, 0.27],
            face_V[0] + [0.0, -0.09, 0.28],
            face_V[269] + [0.0, -0.09, 0.27],
            face_V[409] + [0.04, -0.08, 0.23],
            face_V[291] + [0.14, -0.05, 0.12],
        ])
        radii = np.array([[0.09, 0.08], [0.15, 0.16], [0.18, 0.19], [0.17, 0.17], [0.18, 0.19], [0.15, 0.16], [0.09, 0.08]])
        return tube_along_curve(pts, radii, n_seg=14, cap_ends=True)

    fV, fF = loop_subdivide(face_V, CANON_FACES)
    fV, fF = loop_subdivide(fV, fF)

    mouth_c = 0.5 * (face_V[13] + face_V[14])
    mouth_rx = 0.55 * abs(float(face_V[291, 0] - face_V[61, 0]))
    nose_bot_z = float(face_V[2, 2])
    lip_top_z = float(face_V[0, 2])
    chin_z = float(face_V[152, 2])
    face_w = info["face_w"]

    base_thick = {"stubble": 0.09, "short": 0.17, "full": 0.30, "goatee": 0.16}.get(style, 0.16)

    def sdf_beard(pt):
        x, y, z = pt
        md = math.hypot((x - mouth_c[0]) / max(mouth_rx * 1.05, 0.8), (z - (mouth_c[2] - 0.02)) / 0.58)
        if md < 1.0:
            return 0.0
        if style in ("short", "full", "stubble"):
            ax = abs(x) / (0.5 * face_w)
            cheek_top = lip_top_z + 0.35 + 1.55 * smoothstep(0.42, 0.95, ax)
            top_lim = (nose_bot_z - 0.14) if abs(x) < mouth_rx * 1.08 else cheek_top
            low_lim = chin_z - (0.55 if style == "full" else 0.25)
            if z > top_lim or z < low_lim:
                return 0.0
            m_top = smoothstep(top_lim, top_lim - 0.22, z)
            m_mouth = smoothstep(1.0, 1.25, md)
            return base_thick * m_top * m_mouth
        if style == "goatee":
            in_chin = (abs(x) < 1.15 * mouth_rx) and (z < float(face_V[17, 2]) + 0.12)
            in_stache = (abs(x) < 1.05 * mouth_rx) and (lip_top_z - 0.05 < z < nose_bot_z - 0.12)
            if not (in_chin or in_stache):
                return 0.0
            m_side = 1.0 - smoothstep(0.85 * mouth_rx, 1.15 * mouth_rx, abs(x))
            return base_thick * m_side
        return 0.0

    thick = np.array([sdf_beard(p) for p in fV], dtype=float)
    sel_F = [f for f in fF if (thick[f[0]] + thick[f[1]] + thick[f[2]]) > 0.05]
    if not sel_F:
        return np.zeros((0, 3)), np.zeros((0, 3), dtype=np.int32)
    used = sorted(set(v for f in sel_F for v in f))
    remap = {v: i for i, v in enumerate(used)}
    sV = fV[used].copy()
    sF = np.array([[remap[v] for v in f] for f in sel_F], dtype=np.int32)
    sT = np.maximum(thick[used], 0.05)
    return close_thick_patch(sV, sF, out_off=sT, in_off=0.22, n_smooth=3)


def build_glasses(pts478, face_V, info, traits):
    """Toy-safe eyeglasses (>=0.50 mm minimum rim/bridge/temple thickness at 10 mm head height!).
    Supports: none, rect_thick, rect_wire, round/round_wire, oval/oval_wire, rectangular.
    """
    style = str(traits.get("glasses", "none")).lower()
    if style == "none":
        return np.zeros((0, 3)), np.zeros((0, 3), dtype=np.int32)

    thickness_hint = str(traits.get("glasses_thickness", "medium")).lower()
    is_rect = style in ("rectangular", "rect_thick", "rect_wire")
    is_round = style in ("round", "round_wire")
    is_thick = (style == "rect_thick") or (thickness_hint == "thick")

    # Enforce >=0.50 mm minimum diameter/thickness at 10 mm head height (radius >= 0.25 mm!)
    if is_thick:
        tube_r_xy = 0.255  # 0.51 mm thick
        tube_r_d = 0.270   # 0.54 mm deep
    else:
        # Thin-wire toy-safe floor: 0.50 mm minimum thickness (slightly trimmer vertical front feel via larger lens window)
        tube_r_xy = 0.250  # 0.50 mm minimum
        tube_r_d = 0.255   # 0.51 mm deep

    er_c, el_c = pts478[468], pts478[473]
    eye_z = 0.5 * (er_c[2] + el_c[2]) - 0.04
    nasion_y = float(face_V[168, 1])
    rim_y = min(float(er_c[1]), float(el_c[1]), nasion_y) - (0.58 if is_thick else 0.50)

    # Generous outer lens frame openings so 0.50 mm toy-safe rims reveal full crisp sclera & irises!
    half_w = 1.20 if is_rect else (1.10 if is_round else 1.22)
    half_h = 0.88 if is_rect else (0.94 if is_round else 0.88)
    sep = abs(float(el_c[0] - er_c[0])) * 0.5
    min_sep = half_w + 0.34
    sep = max(sep, min_sep)

    parts = []
    for side in (-1.0, 1.0):
        cx = side * sep
        pts = []
        for k in range(40):
            th = 2.0 * math.pi * k / 40
            ct, st = math.cos(th), math.sin(th)
            if is_rect:
                rx = math.copysign(abs(ct) ** (2.0 / 3.4), ct) * half_w
                rz = math.copysign(abs(st) ** (2.0 / 3.4), st) * half_h
                if rz < 0:
                    rx *= 0.93
            elif is_round:
                rx = ct * half_w
                rz = st * half_h
            else:
                rx = ct * half_w
                rz = st * half_h * 0.94
            pts.append([cx + rx, rim_y, eye_z + rz])
        parts.append(tube_along_curve(np.array(pts), [tube_r_xy, tube_r_d], n_seg=12, closed=True))

    # Sturdy nose bridge anchored firmly BACK into the nose bridge skin (nasion_y + 0.24)
    bx0 = -(sep - half_w * 0.88)
    bx1 = +(sep - half_w * 0.88)
    b_pts = np.array([
        [bx0, rim_y, eye_z + 0.14],
        [bx0 * 0.45, nasion_y - 0.08, eye_z + 0.22],
        [0.0, nasion_y + 0.24, eye_z + 0.24],
        [bx1 * 0.45, nasion_y - 0.08, eye_z + 0.22],
        [bx1, rim_y, eye_z + 0.14],
    ])
    parts.append(tube_along_curve(b_pts, [tube_r_xy, tube_r_d], n_seg=12, cap_ends=True))

    # Sturdy temples tucked tightly along face sides and firmly anchored inside skull/hair/ears
    fw = info["face_w"]
    for side in (-1.0, 1.0):
        t_pts = np.array([
            [side * (sep + half_w * 0.82), rim_y + 0.04, eye_z + 0.18],
            [side * (fw * 0.49 + 0.06), rim_y + 1.40, eye_z + 0.14],
            [side * (fw * 0.46), info["ear_y"] - 0.35, info["ear_z"] + 0.56],
            [side * (fw * 0.32), info["ear_y"] + 0.50, info["ear_z"] + 0.40],
        ])
        parts.append(tube_along_curve(t_pts, [tube_r_xy, tube_r_d], n_seg=12, cap_ends=True))
    return merge_meshes(parts)


def normalize_bodies_to_canonical(bodies, chin_z, crown_z, target_height_mm=CANONICAL_HEIGHT_MM):
    """Uniformly scale and shift all bodies so bare chin sits at Z=0 and bare crown at Z=target_height_mm."""
    span = max(crown_z - chin_z, 1e-6)
    sc = target_height_mm / span
    out = {}
    z_min, z_max = float("inf"), float("-inf")
    for name, (V, F, col) in bodies.items():
        if len(V) == 0 or len(F) == 0:
            continue
        Vn = V.copy().astype(float)
        Vn[:, 0] *= sc
        Vn[:, 1] *= sc
        Vn[:, 2] = (Vn[:, 2] - chin_z) * sc
        Vn, Fn = ensure_outward(Vn, F)
        out[name] = (Vn, Fn, col)
        z_min = min(z_min, float(Vn[:, 2].min()))
        z_max = max(z_max, float(Vn[:, 2].max()))
    return out, {"scale": round(sc, 5), "z_min_mm": round(z_min, 3), "z_max_mm": round(z_max, 3),
                 "chin_z_mm": 0.0, "crown_z_mm": round(target_height_mm, 3)}


def build_head_bodies(
    pts478_mm,
    canon_mm,
    traits,
    colors,
    blendshapes=None,
    smile_ratio=0.0,
    color_mode="u1_4color",
):
    """Build normalized watertight multi-body head dict `{name: (V, F, hex_color)}` + metadata."""
    pts478 = np.asarray(pts478_mm, dtype=float)
    canon_arr = np.asarray(canon_mm, dtype=float)
    t_dict = dict(traits)
    t_dict["smile_ratio"] = float(smile_ratio)

    skin_parts, info = build_head_and_neck(pts478, canon_arr, t_dict, blendshapes=blendshapes)
    head_skin = merge_meshes(skin_parts)

    if color_mode == "clay":
        bodies_raw = {"head_skin": (head_skin[0], head_skin[1], CLAY_COLOR)}
        bodies, norm_meta = normalize_bodies_to_canonical(bodies_raw, info["chin_z"], info["crown_z"])
        return bodies, {**info, **norm_meta, "u1_colors": {"skin": CLAY_COLOR}, "body_colors_u1": {"head_skin": CLAY_COLOR}, "body_colors_full": {"head_skin": CLAY_COLOR}}

    eye_white, eye_dark = build_eyes(pts478, info["face_V"])
    brows = build_brows(info["face_V"], info["fem"])
    hair = build_hair(info, t_dict)
    beard = build_beard(info["face_V"], info, t_dict)
    glasses = build_glasses(pts478, info["face_V"], info, t_dict)

    skin_col = colors["skin"]
    hair_col = colors["hair"]
    eye_col = colors.get("eye", U1_DARK)
    lip_col = colors.get("lip", skin_col)

    # Strict <=4-color Snapmaker U1 consolidation:
    # Spool 1: skin (head + neck + ears + sculpted lips)
    # Spool 2: white sclera (#f3f1ec)
    # Spool 3: dark (#1d1a18: irises/pupils + glasses [+ brows when hair is light/gray/white])
    # Spool 4: hair (+ beard + brows)
    hair_is_light = (hair_col.lower() in LIGHT_HAIR_HEXES) or (t_dict.get("hair_color") in ("white", "gray", "blond"))
    u1_brow_col = U1_DARK if hair_is_light else hair_col
    u1_colors = {
        "skin": skin_col,
        "white": U1_WHITE,
        "dark": U1_DARK,
        "hair": hair_col,
    }
    body_colors_u1 = {
        "head_skin": skin_col,
        "eye_white": U1_WHITE,
        "eye_dark": U1_DARK,
        "brows": u1_brow_col,
        "hair": hair_col,
        "beard": hair_col if t_dict.get("hair", "none") != "none" else (hair_col or U1_DARK),
        "glasses": U1_DARK,
    }
    body_colors_full = {
        "head_skin": skin_col,
        "eye_white": U1_WHITE,
        "eye_dark": eye_col,
        "brows": "#8f8a82" if t_dict.get("hair_color") in ("white", "gray") else hair_col,
        "hair": hair_col,
        "beard": hair_col,
        "glasses": "#161618" if str(t_dict.get("glasses", "")).lower() in ("rect_thick", "thick") else "#5c5348",
        "lips": lip_col,
    }

    palette = body_colors_u1 if color_mode == "u1_4color" else body_colors_full
    bodies_raw = {
        "head_skin": (head_skin[0], head_skin[1], palette["head_skin"]),
        "eye_white": (eye_white[0], eye_white[1], palette["eye_white"]),
        "eye_dark": (eye_dark[0], eye_dark[1], palette["eye_dark"]),
        "brows": (brows[0], brows[1], palette["brows"]),
    }
    if color_mode == "full":
        lips = build_lips(info["face_V"], info["fem"])
        if len(lips[1]) > 0:
            bodies_raw["lips"] = (lips[0], lips[1], palette["lips"])
    if len(hair[1]) > 0:
        bodies_raw["hair"] = (hair[0], hair[1], palette["hair"])
    if len(beard[1]) > 0:
        bodies_raw["beard"] = (beard[0], beard[1], palette["beard"])
    if len(glasses[1]) > 0:
        bodies_raw["glasses"] = (glasses[0], glasses[1], palette["glasses"])

    if color_mode == "u1_4color":
        uniq = sorted(set(c.lower() for _, _, c in bodies_raw.values()))
        assert len(uniq) <= 4, f"U1 4-color mode exceeded 4 filament colors: {uniq}"

    bodies, norm_meta = normalize_bodies_to_canonical(bodies_raw, info["chin_z"], info["crown_z"])
    meta = {
        **info,
        **norm_meta,
        "u1_colors": u1_colors,
        "body_colors_u1": body_colors_u1,
        "body_colors_full": body_colors_full,
    }
    return bodies, meta


def write_multi_obj(bodies_dict, out_path):
    """Write multiple named closed meshes with smooth vertex normals (`vn`) into one .obj file."""
    lines = ["# SolidCraft v2 multi-body realistic figurine head (units: mm, 10 mm chin-to-crown, chin Z=0, facing -Y)"]
    v_off = 1
    stats = {}
    for name, (V, F, color) in bodies_dict.items():
        if len(V) == 0 or len(F) == 0:
            continue
        N = compute_vertex_normals(V, F)
        lines.append(f"o {name}")
        for x, y, z in V:
            lines.append(f"v {x:.4f} {y:.4f} {z:.4f}")
        for nx, ny, nz in N:
            lines.append(f"vn {nx:.4f} {ny:.4f} {nz:.4f}")
        for a, b, c in F:
            i0, i1, i2 = a + v_off, b + v_off, c + v_off
            lines.append(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}")
        v_off += len(V)
        stats[name] = {
            "verts": int(len(V)),
            "tris": int(len(F)),
            "color": color,
            "volume_mm3": round(signed_volume(V, F), 4),
        }
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    Path(out_path).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return stats
