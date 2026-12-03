"""Illustration assets (SVG-like line art in the KICE style): bags, balls, cards, dice, coins, chairs, boxes, tables.
Each asset draws into its own local frame (units ~ 1 per ball diameter) and returns (prims, labels, bbox);
the scene lays several assets out left-to-right, each with an optional caption underneath."""
from __future__ import annotations
import math
import numpy as np
from .geom import V, unit
HANGUL = lambda s: any("\uac00" <= ch <= "\ud7a3" for ch in str(s))

def circ(c, r, n=72):
    return [V(c[0] + r * math.cos(t), c[1] + r * math.sin(t)) for t in np.linspace(0, 2 * math.pi, n, endpoint=False)]
def rrect(x0, y0, x1, y1, r, n=6):
    pts = []
    for cx, cy, a0 in ((x1 - r, y1 - r, 0), (x0 + r, y1 - r, 90), (x0 + r, y0 + r, 180), (x1 - r, y0 + r, 270)):
        for t in np.linspace(a0, a0 + 90, n):
            pts.append(V(cx + r * math.cos(math.radians(t)), cy + r * math.sin(math.radians(t))))
    return pts
def rot(pts, c, t):
    ct, st = math.cos(t), math.sin(t)
    return [V(c[0] + ct * (p[0] - c[0]) - st * (p[1] - c[1]), c[1] + st * (p[0] - c[0]) + ct * (p[1] - c[1])) for p in pts]
def catmull(ctrl, n):
    P = [np.array(p, float) for p in ctrl]; out = []
    for i in range(len(P) - 1):
        p0 = P[max(i - 1, 0)]; p1 = P[i]; p2 = P[i + 1]; p3 = P[min(i + 2, len(P) - 1)]
        for t in np.linspace(0, 1, n, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-1]); return out
def nm(v):
    try:
        f = float(v); return str(int(f)) if f.is_integer() else str(v)
    except (TypeError, ValueError): return str(v)

class Art:
    """Collector: prims are (pts, dict(closed, width, fill, stroke, dash, layer)); labels are (text, pos, size, color)."""
    def __init__(self, Prim, Label, STYLE):
        self.Prim, self.Label, self.S = Prim, Label, STYLE
        self.prims, self.labels = [], []
    def path(self, pts, closed=False, width=None, fill=None, stroke="#000000", dash=None, layer=1):
        self.prims.append(self.Prim(pts, closed=closed, width=self.S["w"] if width is None else width, fill=fill,
                                    stroke=stroke, dash=dash, layer=layer))
    def text(self, s, p, scale=1.0, color="#000000"):
        s = nm(s)
        tex = s if (s.startswith("\\") or "$" in s or HANGUL(s)) else r"\mathrm{%s}" % s
        self.labels.append(self.Label(tex, "fixed", {"p": V(*p)}, fs=self.S["font"] * scale, color=color))
    def bbox(self):
        P = np.vstack([p.pts for p in self.prims]) if self.prims else np.zeros((1, 2))
        lo, hi = P.min(0), P.max(0)
        for L in self.labels:
            c = L.data["p"]; lo = np.minimum(lo, c - V(0.3, 0.3)); hi = np.maximum(hi, c + V(0.3, 0.3))
        return lo, hi

# ----------------------------------------------------------------- balls and tiles
def ball(A, c, r, kind, txt=None):
    fill = {"white": "#ffffff", "black": "#3a3a3a", "gray": "#bdbdbd"}[kind]
    A.path(circ(c, r), closed=True, fill=fill, width=A.S["w"], layer=2)
    if kind in ("gray", "black"):   # radial shading, lighter toward the upper left (KICE balls)
        lo, hi = (0xbd, 0xf2) if kind == "gray" else (0x3a, 0x6a)
        for j in range(1, 9):
            f = 1 - j / 9.5; col = "#%02x%02x%02x" % ((int(lo + (hi - lo) * j / 8),) * 3)
            cc = V(c[0] - 0.28 * r * (1 - f), c[1] + 0.3 * r * (1 - f))
            A.path(circ(cc, r * f, 48), closed=True, width=0, fill=col, stroke="#00000000", layer=2)
    if txt is not None and str(txt) != "":
        A.text(txt, c, 0.95, "#ffffff" if kind == "black" else "#000000")
def tile(A, c, s, txt, tilt=0.0, double=True, aspect=1.0, shadow=False, scale=1.0, corner=0.12, pattern=None):
    """card/tile of width s and height s*aspect, rounded corners (corner = radius / s), optional inner border, drop
    shadow and a decorative band of wave arcs (pattern="wave", the KICE 카드 무늬) along the bottom"""
    w, h = s / 2, s * aspect / 2
    pts = rrect(c[0] - w, c[1] - h, c[0] + w, c[1] + h, max(corner, 0.005) * s)
    if shadow:
        sh = [V(p[0] + 0.06 * s, p[1] - 0.06 * s) for p in rot(pts, c, tilt)]
        A.path(sh, closed=True, fill="#9c9c9c", width=0, stroke="#00000000", layer=2)
    A.path(rot(pts, c, tilt), closed=True, fill="#ffffff", width=A.S["w"], layer=2)
    if double:
        q = rrect(c[0] - w * 0.8, c[1] - h * 0.8, c[0] + w * 0.8, c[1] + h * 0.8, 0.08 * s)
        A.path(rot(q, c, tilt), closed=True, width=A.S["w"] * 0.7, layer=2)
    if pattern == "wave":                     # 청해파: rows of overlapping concentric half-circles at the bottom
        r = s / 8.0; base = c[1] - h + 0.02 * s
        for row in range(2):
            y = base + row * r * 0.55
            xs = np.arange(c[0] - w + r * (1 if row == 0 else 0.5), c[0] + w - r * 0.4, r * (2 if row == 0 else 2))
            for x in xs:
                for kk, rr in enumerate((r, r * 0.66, r * 0.33)):
                    arc = [V(x + rr * math.cos(t), y + rr * math.sin(t)) for t in np.linspace(0, math.pi, 14)]
                    arc = [V(min(max(p[0], c[0] - w), c[0] + w), p[1]) for p in arc]
                    A.path(rot(arc, c, tilt), width=A.S["w"] * 0.35, stroke="#555555", layer=2)
        A.path(rot([V(c[0] - w, base + r * 1.5), V(c[0] + w, base + r * 1.5)], c, tilt), width=0.01, stroke="#00000000", layer=2)
        txt_c = V(c[0], c[1] + 0.08 * s * aspect)
    else:
        txt_c = c
    if txt is not None: A.text(txt, txt_c, scale)

def _items(spec, kind):
    """[1, 2, 3] -> numbered items; 3 -> three unnumbered items."""
    if spec is None: return []
    if isinstance(spec, (int, float)) and not isinstance(spec, bool): return [(None, kind)] * int(spec)
    return [(nm(v), kind) for v in spec]
def rows_for(n, maxw=4):
    table = {1: [1], 2: [2], 3: [2, 1], 4: [2, 2], 5: [2, 3], 6: [3, 3], 7: [2, 3, 2], 8: [3, 2, 3], 9: [3, 3, 3], 10: [3, 4, 3],
             11: [4, 3, 4], 12: [4, 4, 4]}
    return table.get(n) or [maxw] * (n // maxw) + ([n % maxw] if n % maxw else [])

# ----------------------------------------------------------------- bag (주머니)
def bag(A, white=None, black=None, gray=None, cards=None, size=None, layout=None, rows=None):
    """KICE 주머니: a squat round sack, a ruffled opening above a gathered neck, a twisted cord tied round the neck whose
    two ends hang down the left shoulder. Balls are scattered (staggered rows), cards stand in neat rows."""
    items = _items(white, "white") + _items(black, "black") + _items(gray, "gray") + _items(cards, "card")
    n = max(1, len(items)); has_cards = any(it[1] == "card" for it in items)
    if rows is not None:                                     # rows=[3, 2]: items per row, top to bottom
        rows = [int(v) for v in rows]
    elif has_cards:
        per = n if n <= 5 else {6: 3, 7: 4, 8: 4, 9: 5, 10: 5, 11: 6, 12: 6}.get(n, 6)
        rows = [per] * (n // per) + ([n % per] if n % per else [])
    else:
        rows = rows_for(n, 4 if n <= 12 else 5)
    pitch = 1.05 if has_cards else 1.22
    cw = max(rows) * pitch; chh = len(rows) * (1.25 if has_cards else 1.0)
    hw = max(cw / 2 + 1.0, 2.3); Hh = max(chh + 1.3, 2.7)
    top = Hh + 0.15; nb = 0.55                                    # neck height, half-width of the gathered neck
    body = catmull([(-nb, top), (-nb - 0.35, top - 0.25), (-hw * 0.8, Hh * 0.72), (-hw, Hh * 0.38), (-hw * 0.93, Hh * 0.08),
                    (-hw * 0.6, -0.12), (0, -0.2), (hw * 0.6, -0.12), (hw * 0.93, Hh * 0.08), (hw, Hh * 0.38),
                    (hw * 0.8, Hh * 0.72), (nb + 0.35, top - 0.25), (nb, top)], 12)
    A.path(body, fill="#ffffff", width=A.S["w"], layer=0)
    # gathered neck flaring into the ruffled opening
    ht = 0.75; rw = nb * 2.3
    for sgn in (-1, 1):
        A.path(catmull([(sgn * nb, top), (sgn * nb * 0.95, top + 0.2), (sgn * rw * 0.85, top + ht * 0.8), (sgn * rw, top + ht)], 8),
               width=A.S["w"], layer=0)
    rim = [V(rw * math.cos(t), top + ht + 0.2 * math.sin(t) + 0.045 * math.cos(11 * t)) for t in np.linspace(0, 2 * math.pi, 110, endpoint=False)]
    A.path(rim, closed=True, fill="#ffffff", width=A.S["w"], layer=0)
    A.path([V(rw * 0.82 * math.cos(t), top + ht + 0.13 * math.sin(t)) for t in np.linspace(math.pi * 0.08, math.pi * 0.92, 30)],
           width=A.S["w"] * 0.55, stroke="#555555", layer=0)
    for k in range(8):
        u = -1 + 2 * (k + 0.5) / 8
        A.path([V(nb * 0.9 * u, top + 0.12), V(rw * 0.8 * u, top + ht - 0.12)], width=A.S["w"] * 0.45, stroke="#777777", layer=0)
    # twisted cord round the neck, two ends hanging down the left shoulder (kept clear of the contents)
    yb = top + 0.08
    step = 1.28 if has_cards else 1.12
    ys = [Hh * 0.42 + step * ((len(rows) - 1) / 2 - ri) for ri in range(len(rows))]
    ytop = ys[0] + (0.6 if has_cards else 0.5)
    for k in range(7):
        x = -nb + 2 * nb * (k + 0.5) / 7
        A.path(rot([V(x - 0.09, yb - 0.06), V(x + 0.09, yb - 0.06), V(x + 0.09, yb + 0.06), V(x - 0.09, yb + 0.06)], V(x, yb), 0.6),
               closed=True, fill="#bdbdbd", width=A.S["w"] * 0.5, layer=1)
    for j in range(2):
        ex = -max(cw / 2 + 0.05, nb + 0.9) - 0.32 * j
        ey = max(ytop + 0.35 - 0.15 * j, top - 1.5)
        end = V(ex, ey); p0 = V(-nb + 0.05, yb)
        cord = catmull([p0, V(p0[0] - 0.3, yb - 0.15), V((p0[0] + end[0]) / 2 - 0.05, (yb + end[1]) / 2 + 0.05), end], 10)
        A.path(cord, width=A.S["w"] * 3.2, stroke="#5a5a5a", layer=3)
        A.path(cord, width=A.S["w"] * 2.0, stroke="#c8c8c8", layer=3)
        for t in np.linspace(-0.12, 0.12, 4):                     # tassel
            A.path([end, V(end[0] + t - 0.08, end[1] - 0.22)], width=A.S["w"] * 0.6, stroke="#444444", layer=3)
    # contents
    by = {}
    for it in items: by.setdefault(it[1], []).append(it)
    order = []
    while any(by.values()):
        for k in list(by):
            if by[k]: order.append(by[k].pop(0))
    k = 0
    for ri, cnt in enumerate(rows):
        xs = (np.arange(cnt) - (cnt - 1) / 2) * pitch
        for ci, x in enumerate(xs):
            if k >= len(order): break
            txt, kind = order[k]; k += 1
            if kind == "card":
                tile(A, V(x, ys[ri]), 0.82, txt, aspect=1.3, shadow=True, scale=1.25, double=False)
            else:   # scattered look: alternate rows shifted, small vertical jitter
                jit = 0.08 * math.sin(2.3 * k + ri)
                ball(A, V(x + (0.3 if ri % 2 else -0.1), ys[ri] + jit), 0.45, kind, txt)

def balls(A, white=None, black=None, gray=None, cluster=False):
    items = _items(white, "white") + _items(black, "black") + _items(gray, "gray")
    if cluster:   # heap of small balls (상자 옆의 공 무더기)
        n = len(items); rows = []
        while sum(rows) < n: rows.append(min(len(rows) + 3, n - sum(rows)))
        k = 0
        for ri, cnt in enumerate(rows):
            for j in range(cnt):
                ball(A, V(j * 0.62 + 0.31 * ri, -ri * 0.5), 0.3, items[k][1]); k += 1
        return
    for i, (txt, kind) in enumerate(items):
        ball(A, V(i * 1.25, 0), 0.5, kind, txt)

def cards(A, items, tilt=False, captions=None, arrows=False, double=False, shape="portrait", shadow=None,
          corner="round", pattern=None):
    """a row of cards; tilt=true scatters them (alternating up/down, each turned a little) like KICE's 카드 삽화.
    shape: portrait | tall | square | landscape; corner: round | sharp; pattern="wave" adds the bottom wave band."""
    aspect = {"portrait": 1.22, "tall": 1.4, "square": 1.0, "landscape": 0.8}.get(str(shape), 1.22)
    rad = 0.02 if str(corner) == "sharp" else 0.12
    shadow = tilt if shadow is None else bool(shadow)
    for i, t in enumerate(items):
        c = V(i * 1.3, ((0.32 if i % 2 else -0.32) if tilt else 0))
        tt = ((-0.28 if i % 2 else 0.3) * (1 if (i // 2) % 2 == 0 else 0.7)) if tilt else 0.0
        tile(A, c, 0.9, t, tt, double=double, aspect=aspect, shadow=shadow, scale=1.3, corner=rad,
             pattern=str(pattern) if pattern else None)
        if captions:
            cap = captions[i] if i < len(captions) else ""
            y0 = -0.55 * aspect - 0.1
            if arrows:                        # short arrow with a small filled head (KICE)
                A.path([V(c[0], y0 - 0.08), V(c[0], y0 - 0.42)], width=A.S["w"] * 0.8)
                A.path([V(c[0] - 0.05, y0 - 0.2), V(c[0], y0 - 0.06), V(c[0] + 0.05, y0 - 0.2)], closed=True,
                       fill="#000000", width=A.S["w"] * 0.5)
            for li, line in enumerate(str(cap).split("\\n")):
                A.text(line, V(c[0], (y0 - 0.72 if arrows else y0 - 0.35) - 0.42 * li), 0.8)

def dice(A, k=None, top=1, left=None, right=None):
    """a die drawn isometrically (KICE): faces top / left / right show the given numbers"""
    left = int(k) if k is not None else (2 if left is None else int(left)); right = 3 if right is None else int(right)
    s = 1.0; c30, s30 = math.cos(math.pi / 6) * s, math.sin(math.pi / 6) * s
    O = V(0, 0)                                                  # front-bottom corner
    L = [O, V(-c30, s30), V(-c30, s30 + s), V(0, s)]               # left face: o, u(left), o+u+v, v(up)
    R = [O, V(c30, s30), V(c30, s30 + s), V(0, s)]
    T = [V(0, s), V(-c30, s30 + s), V(0, 2 * s30 + s), V(c30, s30 + s)]
    for face in (L, R, T):
        A.path(face, closed=True, fill="#ffffff", width=A.S["w"])
    def pips(o, u, v, n):
        lay = {1: [(.5, .5)], 2: [(.25, .75), (.75, .25)], 3: [(.25, .75), (.5, .5), (.75, .25)],
               4: [(.27, .27), (.27, .73), (.73, .27), (.73, .73)], 5: [(.27, .27), (.27, .73), (.5, .5), (.73, .27), (.73, .73)],
               6: [(.27, .25), (.27, .5), (.27, .75), (.73, .25), (.73, .5), (.73, .75)]}[n]
        r = (0.17 if n == 1 else 0.085) * s
        for a_, b_ in lay:
            c = o + a_ * u + b_ * v
            # pip as an ellipse in the face plane
            A.path([c + r * math.cos(t) * unit2(u) + r * math.sin(t) * unit2(v) for t in np.linspace(0, 2 * math.pi, 24)],
                   closed=True, fill="#000000", width=0, layer=2)
    pips(O, L[1] - O, L[3] - O, left); pips(O, R[1] - O, R[3] - O, right)
    pips(T[0], T[1] - T[0], T[3] - T[0], int(top))
def unit2(v):
    n = math.hypot(v[0], v[1]); return v / n if n else v
def rrect_poly(face):
    return face

def _crane(A, c, r):
    """the crane (학) of the 500-won coin, flying up-left to right: long wings, neck and beak to the right"""
    def P(u, v): return V(c[0] + u * r, c[1] + v * r)
    wing = [P(-0.55, 0.05), P(-0.3, 0.55), P(-0.1, 0.7), P(-0.05, 0.35), P(0.1, 0.12), P(-0.15, 0.0)]
    A.path(wing, closed=True, fill="#bdbdbd", width=A.S["w"] * 0.6, stroke="#333333", layer=3)
    A.path([P(-0.3, 0.45), P(-0.12, 0.12)], width=A.S["w"] * 0.4, stroke="#333333", layer=3)
    A.path([P(-0.2, 0.52), P(-0.06, 0.15)], width=A.S["w"] * 0.4, stroke="#333333", layer=3)
    body = [P(-0.5, -0.22), P(-0.15, -0.05), P(0.25, 0.05), P(0.45, 0.12), P(0.62, 0.2), P(0.45, 0.06), P(0.2, -0.12), P(-0.2, -0.25)]
    A.path(body, closed=True, fill="#ffffff", width=A.S["w"] * 0.6, stroke="#333333", layer=3)
    A.path([P(-0.5, -0.22), P(-0.7, -0.35)], width=A.S["w"] * 0.5, stroke="#333333", layer=3)   # legs
    A.path([P(-0.45, -0.25), P(-0.62, -0.42)], width=A.S["w"] * 0.5, stroke="#333333", layer=3)
def coins(A, faces, captions=None, arrows=False, year=2025):
    """500-won coins (동전): 앞면 = the crane and 오백원, 뒷면 = the year, a large 500 and 한국은행 with a dotted rim"""
    gap = 1.6
    if captions: gap = max(gap, max(len(str(c)) for c in captions) * 0.32 + 0.35)
    for i, f in enumerate(faces):
        c = V(i * gap, 0)
        A.path(circ(c, 0.62), closed=True, fill="#f2f2f2", width=A.S["w"])
        A.path(circ(c, 0.55), closed=True, width=A.S["w"] * 0.5, stroke="#555555")
        heads = str(f) in ("앞면", "H", "heads", "front")
        if heads:
            _crane(A, V(c[0], c[1] + 0.1), 0.48)
            A.text("오백원", V(c[0], c[1] - 0.33), 0.42)
        else:
            for t in np.linspace(0, 2 * math.pi, 40, endpoint=False):       # dotted rim
                A.path(circ(V(c[0] + 0.5 * math.cos(t), c[1] + 0.5 * math.sin(t)), 0.012, 6), closed=True, fill="#444444", width=0, layer=3)
            A.text(str(year), V(c[0], c[1] + 0.3), 0.38)
            A.text(r"\mathbf{500}", V(c[0], c[1] + 0.02), 1.05)
            A.text("한국은행", V(c[0], c[1] - 0.3), 0.36)
        A.text(f, V(c[0], -0.98), 0.8)
        if captions:
            A.path([V(c[0], -1.25), V(c[0], -1.7)], width=A.S["w"] * 0.9)
            A.path([V(c[0] - 0.1, -1.4), V(c[0], -1.25), V(c[0] + 0.1, -1.4)], width=A.S["w"] * 0.9)
            for li, line in enumerate(str(captions[i] if i < len(captions) else "").split("\\n")):
                A.text(line, V(c[0], -2.0 - 0.42 * li), 0.72)

def chairs(A, numbers):
    sub = Art(A.Prim, A.Label, A.S); _chairs(sub, numbers)
    for p in sub.prims: p.pts = p.pts * 1.7; A.prims.append(p)
    for L in sub.labels: L.data["p"] = L.data["p"] * 1.7; A.labels.append(L)
def _chairs(A, numbers, start=None):
    """folding chairs set out on a circle, facing its centre, seen from the front and a little above (KICE 원형 의자).
    numbers go counter-clockwise from the top-left seat ("" = number not visible); a seat whose backrest faces away
    from the viewer never shows its number."""
    n = len(numbers)
    R, k = 2.15, 0.62                               # floor circle radius, vertical squash of the floor (view from above)
    def P(x, y, z): return V(x, y * k + z)          # floor (x, y), height z -> page
    for j, col in enumerate(np.linspace(0xf6, 0xe6, 8).astype(int)):     # soft floor shadow (vignette), darker inside
        rr = 3.0 * (1 - j * 0.07)
        A.path([P(rr * math.cos(t), rr * math.sin(t) + 0.15, -0.05) for t in np.linspace(0, 2 * math.pi, 96)], closed=True,
               fill="#%02x%02x%02x" % (col, col, col), width=0, stroke="#00000000", layer=0)
    t0 = math.pi / 2 + (math.pi / n if start is None else 0) if n % 2 == 0 else math.pi / 2
    chairs_ = []
    for i, num in enumerate(numbers):
        t = t0 + 2 * math.pi * i / n
        chairs_.append((math.sin(t), t, num))
    for rank, (_, t, num) in enumerate(sorted(chairs_, key=lambda c: -c[0])):     # far chairs first
        cx, cy = R * math.cos(t), R * math.sin(t)
        dx, dy = -math.cos(t), -math.sin(t) - 0.45          # facing the centre, turned a little toward the viewer
        nn = math.hypot(dx, dy); dx, dy = dx / nn, dy / nn
        ex, ey = -dy, dx                                    # chair's left-right axis
        hw, sd, sh, bh0, bh1 = 0.34, 0.62, 0.62, 0.74, 1.38
        def L(u, v, z): return P(cx + ex * u + dx * v, cy + ey * u + dy * v, z)
        lay = 1 + rank * 4
        front = dy < 0.05                                   # backrest front visible to the viewer
        g = A.S["w"]
        def tube(pts, layer):                               # steel tube: dark outline, light core
            A.path(pts, width=g * 2.6, stroke="#3a3a3a", layer=layer)
            A.path(pts, width=g * 1.3, stroke="#c8c8c8", layer=layer)
        def rounded(u0, u1, z0, z1, r, vz, nseg=7):         # rounded panel in the chair's (u, z) plane, v = vz(z)
            pts = []
            for (cu, cz, a0) in ((u1 - r, z1 - r, 0), (u0 + r, z1 - r, 90), (u0 + r, z0 + r, 180), (u1 - r, z0 + r, 270)):
                for a in np.linspace(a0, a0 + 90, nseg):
                    uu, zz = cu + r * math.cos(math.radians(a)), cz + r * math.sin(math.radians(a))
                    pts.append(L(uu, vz(zz), zz))
            return pts
        def seatpoly(z, shrink=0.0):
            r = 0.07; pts = []
            for (cu, cv, a0) in ((hw - r, sd / 2 - r, 0), (-hw + r, sd / 2 - r, 90), (-hw + r, -sd / 2 + r, 180), (hw - r, -sd / 2 + r, 270)):
                for a in np.linspace(a0, a0 + 90, 6):
                    pts.append(L(cu + r * math.cos(math.radians(a)) - shrink, cv + r * math.sin(math.radians(a)), z))
            return pts
        tilt = lambda z: -sd / 2 - 0.12 * (z - sh) / (bh1 - sh)      # backrest leans back a little
        # folding frame: rear legs from the backrest top down to the floor in front, front legs crossing back
        far_lay, near_lay = (lay, lay + 3) if front else (lay + 3, lay)
        for u in (-hw - 0.02, hw + 0.02):
            tube([L(u, tilt(bh1 - 0.05), bh1 - 0.05), L(u, sd / 2 + 0.12, 0)], lay + 1)
            tube([L(u, sd / 2 - 0.04, sh), L(u, -sd / 2 - 0.2, 0)], lay + 1)
        tube([L(-hw, sd / 2 + 0.03, 0.14), L(hw, sd / 2 + 0.03, 0.14)], lay + 1)    # cross bar near the floor
        seat_lay, back_lay = (lay + 3, lay + 2) if front else (lay + 2, lay + 3)
        A.path(seatpoly(sh - 0.035), closed=True, fill="#9e9e9e", width=g, layer=seat_lay)       # seat thickness
        A.path(seatpoly(sh), closed=True, fill="#d2d2d2", width=g, layer=seat_lay)
        back = rounded(-hw - 0.03, hw + 0.03, bh0, bh1, 0.12, tilt)
        A.path(back, closed=True, fill="#e2e2e2" if front else "#c4c4c4", width=g, layer=back_lay)
        if front and str(num) != "":
            c = np.mean(back, 0)
            A.text(num, c, 0.95)

def boxes(A, labels, balls_=0, white=None, black=None, gray=None, pile=None, depth=2.0, size=2.0):
    """boxes at a size comparable with the other assets (a box front is `size` units, the 주머니 is about 6 wide)"""
    sub = Art(A.Prim, A.Label, A.S); _boxes(sub, labels, balls_, white, black, gray, pile, depth)
    for p in sub.prims: p.pts = p.pts * size; A.prims.append(p)
    for L in sub.labels:                      # keep the text size relative to the drawing
        A.labels.append(A.Label(L.tex, L.kind, {**L.data, "p": L.data["p"] * size}, fs=L.fs * size, color=L.color))

def _boxes(A, labels, balls_=0, white=None, black=None, gray=None, pile=None, depth=2.0):
    """long open-top boxes (상자) seen from the front-left, each labelled on its front; white=/black=/gray= are counts
    per box (a list, one entry per box) of balls lying inside; pile=n draws a heap of n gray balls to the left."""
    def per(v):
        if v is None: return [0] * len(labels)
        if isinstance(v, (int, float)): return [int(v)] + [0] * (len(labels) - 1)
        return [int(x) for x in v] + [0] * (len(labels) - len(v))
    W, Bk, G = per(white), per(black), per(gray)
    x0 = 0.0
    if pile or (balls_ and not any(W + Bk + G)):
        n = int(pile or balls_); rws = []; k = n; rr = 4
        while k > 0: rws.append(min(rr, k)); k -= rr
        for ri, cnt in enumerate(rws):
            for j in range(cnt): ball(A, V(j * 0.5 + 0.2 * ri, 0.22 + ri * 0.4), 0.18, "gray")   # loose heap, gaps
        x0 = max(rws) * 0.5 + 0.2 * len(rws) + 0.2
    # KICE 상자: square front, long opening receding up-right; the back of the floor shows just above the front
    w, h = 0.95, 1.0; dx, dy = 0.4 * depth, 0.65 * depth
    for i, lab in enumerate(labels):
        x = x0 + i * (w + dx + 0.3)
        front = [V(x, 0), V(x + w, 0), V(x + w, h), V(x, h)]
        side = [V(x + w, 0), V(x + w + dx, dy), V(x + w + dx, h + dy), V(x + w, h)]
        A.path(side, closed=True, fill="#ffffff", width=A.S["w"], layer=1)
        rim = [V(x, h), V(x + w, h), V(x + w + dx, h + dy), V(x + dx, h + dy)]
        A.path(rim, closed=True, fill="#ffffff", width=A.S["w"], layer=1)
        # inside: the back-left corner edge down to the floor, and the floor's back edge up to the right wall
        # (the front face, drawn on top, hides whatever lies behind it)
        A.path([V(x + dx, h + dy), V(x + dx, dy)], width=A.S["w"] * 0.8, layer=1)
        xr = x + w + dx * max(0.0, dy - h) / dy           # where the right wall starts to cover the floor's back edge
        if xr > x + dx + 1e-6: A.path([V(x + dx, dy), V(xr, dy)], width=A.S["w"] * 0.8, layer=1)
        # balls inside, lying in the opening: back rows dark, front rows white
        kinds = ["black"] * Bk[i] + ["gray"] * G[i] + ["white"] * W[i]
        if kinds:
            # balls lie in rows across the opening (the rim parallelogram), back rows first, all inside the rim
            cols = 3 if len(kinds) > 4 else 2; rows = (len(kinds) + cols - 1) // cols
            rb = min(0.19, 0.5 * w / cols * 0.98, 0.5 * dy / max(rows, 1) * 1.15)
            tm = min(0.45, (rb * 1.05) / dy)
            for k, kind in enumerate(kinds):
                ri, ci = divmod(k, cols)
                t = (1 - tm) - (1 - 2 * tm) * (ri / max(rows - 1, 1)) if rows > 1 else 0.5
                sx = (ci + 0.5) / cols
                c = V(x + w * sx + dx * t, h + dy * t - rb * 0.55)   # sunk into the box: walls cut the balls
                ball(A, c, rb, kind)
            A.path(side, closed=True, fill="#ffffff", width=A.S["w"], layer=3)  # right wall in front of the balls
        A.path(front, closed=True, fill="#ffffff", width=A.S["w"], layer=3)
        if lab is not None and str(lab) != "": A.text(lab, V(x + w / 2, h / 2), 0.95)

def flipcard(A, front, back, captions=("앞면", "뒷면")):
    for i, t in enumerate((front, back)):
        x = i * 3.0
        A.path(rrect(x - 0.9, -1.2, x + 0.9, 1.2, 0.12), closed=True, fill="#9a9a9a", width=A.S["w"])
        A.path(rrect(x - 0.72, -1.0, x + 0.72, 1.0, 0.05), closed=True, fill="#ffffff", width=A.S["w"] * 0.6)
        A.text(t, V(x, 0), 1.6)
        if captions: A.text(captions[i], V(x, -1.65), 1.2)
    arc = [V(1.5 + 0.38 * math.cos(t), 0.1 + 0.3 * math.sin(t)) for t in np.linspace(-2.05, 2.05, 32)]
    A.path(arc, width=A.S["w"] * 2.0)
    e, p = arc[-1], arc[-5]
    d = unit(e - p)
    A.path([e - d * 0.2 + V(-d[1], d[0]) * 0.04, e, e + d * 0.12 + V(-d[1], d[0]) * 0.16], width=A.S["w"] * 2.0)

def roundtable(A, n, seats=True, shape="circle"):
    r = 2.0
    A.path([V(r * math.cos(t), r * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 160, endpoint=False)], closed=True, fill="#ffffff")
    off = math.pi / 2 if n % 2 else math.pi / 2 - math.pi / n
    for k in range(n):
        t = off + 2 * math.pi * k / n; c = 1.42 * r * V(math.cos(t), math.sin(t))
        A.path(circ(c, 0.26 * r), closed=True, fill="#d4d4d4")

ASSETS = {"bag": bag, "balls": balls, "cards": cards, "dice": dice, "coins": coins, "chairs": chairs, "boxes": boxes,
          "flipcard": flipcard}
