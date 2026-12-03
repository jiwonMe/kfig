"""px transform, label layout, Penrose trio emission, rendering (roger -> SVG -> PNG)."""
from __future__ import annotations
import math, os, json, subprocess, shutil
import numpy as np
from .scene import Scene, Prim, Label, STYLE, tex_size, is_plain
from .geom import V, norm, unit
from .lang import Name as Name_

TOOLS = os.environ.get("KFIG_PENROSE_TOOLS", "/workspace/penrose-kice/tools")

def to_px(scene):
    """Uniform scale so the figure's largest side is STYLE['target'] px (y-up, Penrose convention)."""
    pts = [p.pts for p in scene.prims if len(p.pts)]
    pts += [np.array([p]) for p in scene.points.values()]
    for it in scene.math_items:
        if it[0] == "arrow": pts.append(np.array(it[1]))
    allp = np.vstack(pts) if pts else np.zeros((1, 2))
    ratio = 1.0
    if scene.axes is not None and scene.panel.dim == 2:
        ratio = float(scene.axes.data.get("ratio") or 1.0)
    lo, hi = allp.min(0), allp.max(0)
    span = max(hi[0] - lo[0], (hi[1] - lo[1]) * ratio, 1e-9)
    scene._span = span
    s = float(scene.panel.args.get("_scale", STYLE["target"])) / span
    if getattr(scene, "_ppu", None): s = scene._ppu       # sequence figures: one scale for all panels
    if getattr(scene, "unit_scale", None): s = scene.unit_scale
    if "size" in scene.panel.args:
        s = float(scene.panel.E.ev(scene.panel.args["size"], {})) / span
    c = (lo + hi) / 2
    mx = -1.0 if scene.axes is None and "mirror" in scene.panel.args and float(scene.panel.E.ev(scene.panel.args["mirror"], {})) else 1.0
    # `mirror`: the drawing is flipped left-right on the page (depth/visibility unchanged) — KICE's other-handed view
    T = lambda p: V(mx * (p[0] - c[0]) * s, (p[1] - c[1]) * s * ratio)
    return T, s

def ray_clearance(prims, A, u, far=1e9):
    """distance from A along u to the first drawn line not passing through A"""
    best = far
    for pr in prims:
        P = pr.pts
        if len(P) < 2: continue
        Q = np.vstack([P, P[:1]]) if pr.closed else P
        a, b = Q[:-1], Q[1:]; d = b - a
        den = u[0] * d[:, 1] - u[1] * d[:, 0]
        ok = np.abs(den) > 1e-12
        w = a - A
        t = np.where(ok, (w[:, 0] * d[:, 1] - w[:, 1] * d[:, 0]) / np.where(ok, den, 1), -1)
        sp = np.where(ok, (w[:, 0] * u[1] - w[:, 1] * u[0]) / np.where(ok, den, 1), -1)
        m = ok & (t > 2.0) & (sp >= 0) & (sp <= 1)
        if m.any(): best = min(best, float(t[m].min()))
    return best

def build_px(scene):
    T, s = to_px(scene)
    prims = []
    for p in scene.prims:
        q = Prim([T(x) for x in p.pts], p.closed, p.width, p.dash, p.fill, p.stroke, p.layer, p.kind)
        prims.append(q)
    pts = {k: T(v) for k, v in scene.points.items()}
    labels = []
    for L in scene.labels:
        d = dict(L.data)
        for key in ("p", "a", "b"):
            if key in d: d[key] = T(d[key])
        if "pls" in d: d["pls"] = [np.array([T(x) for x in pl]) for pl in d["pls"]]
        if "foot" in d: d["foot"] = T(d["foot"])
        if "poly" in d: d["poly"] = np.array([T(x) for x in d["poly"]])
        L2 = Label(L.tex, L.kind, d, L.fs, L.color); labels.append(L2)
    extra = []
    for it in scene.math_items:
        k = it[0]
        if k == "arrow":
            a, b = T(it[1][0]), T(it[1][1]); extra.append(arrowhead(a, b, it[2]))
        elif k == "leader":
            pls = [np.array([T(x) for x in pl]) for pl in it[1]]
            u = DIRV.get(it[2], V(1, -1)) if isinstance(it[2], str) else unit(np.asarray(it[2], float))
            u = u / (norm(u) + 1e-12)
            allp = np.vstack(pls)
            anc = allp[int(np.argmax(allp @ u))]
            lab = anc + u * 46 + V(-u[1], u[0]) * 8
            a0 = lab - u * 13; a1 = anc + u * 4
            nrm = V(-(a1 - a0)[1], (a1 - a0)[0]); nrm = nrm / (norm(nrm) + 1e-12)
            mid = (a0 + a1) / 2 + nrm * 0.18 * norm(a1 - a0)
            curve = [(1 - t) ** 2 * a0 + 2 * t * (1 - t) * mid + t * t * a1 for t in np.linspace(0, 1, 20)]
            extra.append(Prim(curve, width=STYLE["axis"]))
            extra.append(arrowhead(curve[-2], curve[-1], STYLE["axis"]))
            labels.append(Label(it[3], "fixed", {"p": lab}))
        elif k == "anglemark":
            B, A, C = [T(scene.proj(p)) for p in it[1]]; mods = it[2]; tex = it[3]
            r = STYLE["arc"] * (1.0 + 0.0)
            prior = sum(1 for e in extra if getattr(e, "kind", "") == "arc" and norm(e.vertex - A) < 1e-6)
            r += prior * 4.5
            a0 = math.atan2(*(B - A)[::-1]); a1 = math.atan2(*(C - A)[::-1])
            da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
            span = abs(da)
            if span > 0.42:
                r *= max(0.62, 0.9 - 0.35 * (span - 0.42))
            narc = 3 if "triple" in mods else 2 if "double" in mods else 1      # KICE: equal angles share the arc count
            if tex:   # KICE: in a tight angle the arc shrinks so the value still fits between the arc and the next line
                mid0 = a0 + da / 2; u0 = V(math.cos(mid0), math.sin(mid0))
                Lw, Lh = tex_size(tex, STYLE["font"])
                ext = 2 * min((Lw / 2) / (abs(u0[0]) + 1e-9), (Lh / 2) / (abs(u0[1]) + 1e-9))
                clr = ray_clearance(prims, A, u0)
                need = r + (narc - 1) * 3.2 + ext + 5
                if clr < need: r = max(STYLE["arc"] * 0.7, r - (need - clr))
            for j in range(narc):
                rr = r + j * 3.2
                arc = [A + rr * V(math.cos(a0 + da * t), math.sin(a0 + da * t)) for t in np.linspace(0, 1, 30)]
                pr = Prim(arc, width=STYLE["w"] * 0.9, kind="arc"); pr.vertex = A
                extra.append(pr)
            r += (narc - 1) * 3.2
            if tex:
                mid = a0 + da / 2
                labels.append(Label(tex, "angle", {"p": A, "dir": V(math.cos(mid), math.sin(mid)), "r": r, "span": abs(da)}))
        elif k == "rightmark":
            B, A, C = [T(scene.proj(p)) for p in it[1]]
            u, w = unit(B - A) * STYLE["right"], unit(C - A) * STYLE["right"]
            extra.append(Prim([A + u, A + u + w, A + w], width=STYLE["w"] * 0.9))
        elif k == "ticks":
            a, b = T(it[1][0]), T(it[1][1]); n = it[2]
            m = (a + b) / 2; d = unit(b - a); nn = V(-d[1], d[0])
            for j in range(n):
                o = m + d * (j - (n - 1) / 2) * 3.2
                extra.append(Prim([o - nn * 4.5, o + nn * 4.5], width=STYLE["w"]))
    prims += extra
    dots = [T(p) for p in scene.dots]; hol = [T(p) for p in scene.hollows]
    return prims, pts, labels, dots, hol

def arrowhead(a, b, w):
    d = unit(b - a); n = V(-d[1], d[0]); L = 7.5 + w; W = 3.0 + 0.6 * w
    tip = b
    return Prim([tip, tip - d * L + n * W, tip - d * L * 0.72, tip - d * L - n * W], closed=True, fill="#000000", width=0.01, layer=3, kind="head")

# ------------------------------------------------------------------ label layout
def sample_obstacles(prims, step=2.0):
    out = []
    for p in prims:
        if p.width <= 0.02 and p.kind != "head": continue
        pts = p.pts
        if p.closed: pts = np.vstack([pts, pts[:1]])
        for i in range(len(pts) - 1):
            a, b = pts[i], pts[i + 1]; n = max(1, int(norm(b - a) / step))
            for t in np.linspace(0, 1, n, endpoint=False): out.append(a + t * (b - a))
        if len(pts): out.append(pts[-1])
    return np.array(out) if out else np.zeros((0, 2))

_s = math.sqrt(0.5)
DIRV = {"left": V(-1, 0), "right": V(1, 0), "top": V(0, 1), "bottom": V(0, -1), "above": V(0, 1), "below": V(0, -1),
        "topleft": V(-_s, _s), "topright": V(_s, _s), "bottomleft": V(-_s, -_s), "bottomright": V(_s, -_s)}

def box_hits(obs, c, w, h, pad=1.5):
    if not len(obs): return 0
    m = (np.abs(obs[:, 0] - c[0]) < w / 2 + pad) & (np.abs(obs[:, 1] - c[1]) < h / 2 + pad)
    return int(m.sum())

def box_overlap(c1, w1, h1, c2, w2, h2, pad=2):
    ox = (w1 + w2) / 2 + pad - abs(c1[0] - c2[0]); oy = (h1 + h2) / 2 + pad - abs(c1[1] - c2[1])
    return max(0, ox) * max(0, oy)

def offset_center(p, d, w, h, gap):
    dx, dy = abs(d[0]) + 1e-9, abs(d[1]) + 1e-9
    t = min((w / 2) / dx, (h / 2) / dy)
    return p + d * (t + gap)

def largest_gap_dir(obs, p, R):
    if not len(obs): return V(1, 1) / math.sqrt(2), 2 * math.pi
    d = obs - p; r = np.sqrt((d ** 2).sum(1))
    m = (r > 1.0) & (r < R)
    if not m.any(): return V(1, 1) / math.sqrt(2), 2 * math.pi
    ang = np.sort(np.arctan2(d[m, 1], d[m, 0]))
    gaps = np.diff(np.r_[ang, ang[0] + 2 * math.pi])
    i = int(np.argmax(gaps)); mid = ang[i] + gaps[i] / 2
    return V(math.cos(mid), math.sin(mid)), gaps[i]

def layout(prims, pts, labels, dots, hol):
    obs = sample_obstacles(prims)
    ptarr = np.array(list(pts.values()) + dots + hol) if (pts or dots or hol) else np.zeros((0, 2))
    allc = np.vstack([obs, ptarr]) if len(obs) else ptarr
    center = allc.mean(0) if len(allc) else V(0, 0)
    boxes = {}; cur = [None]
    def cost_box(c, L, extra=0.0):
        cst = 60 * box_hits(obs, c, L.w, L.h) + extra
        if len(ptarr):
            mm = (np.abs(ptarr[:, 0] - c[0]) < L.w / 2 + 3) & (np.abs(ptarr[:, 1] - c[1]) < L.h / 2 + 3)
            cst += 300 * int(mm.sum())
        for jj, (c2, w2, h2) in boxes.items():
            if jj != cur[0]: cst += 150 * box_overlap(c, L.w, L.h, c2, w2, h2, pad=4)
        return cst
    order = sorted(range(len(labels)), key=lambda i: {"fixed": 0, "xtick": 1, "ytick": 1, "axis": 1, "origin": 1, "angle": 2, "point": 3, "segment": 4, "region": 5, "curve": 6, "free": 3}.get(labels[i].kind, 9))
    def place(i):
        cur[0] = i
        L = labels[i]; d = L.data
        if L.kind == "fixed":
            L.center = d["p"]
        elif L.kind in ("xtick", "ytick", "axis", "origin"):
            # KICE positions first (x ticks below, y ticks left, "y" left of the arrow, O lower-left), then the
            # mirrored/shifted alternatives if a line or dot would cross the label
            p = d["p"]; hw, hh = L.w / 2, L.h / 2
            if L.kind == "xtick":
                cands = [(V(0, -(hh + 4)), 0), (V(-(hw + 3), -(hh + 4)), 8), (V(hw + 3, -(hh + 4)), 8), (V(0, hh + 4), 20),
                         (V(-(hw + 3), hh + 4), 26), (V(hw + 3, hh + 4), 26)]
            elif L.kind == "ytick":
                cands = [(V(-(hw + 5), 0), 0), (V(-(hw + 5), -(hh * 0.6)), 6), (V(-(hw + 5), hh * 0.6), 6),
                         (V(-(hw + 3), hh + 3), 12), (V(-(hw + 3), -(hh + 3)), 12), (V(hw + 5, 0), 20), (V(hw + 3, hh + 3), 26)]
            elif L.kind == "axis" and d["dir"] == "x":
                cands = [(V(0, -(hh + 5)), 0), (V(hw + 6, 0), 6), (V(0, hh + 5), 10)]
            elif L.kind == "axis":
                cands = [(V(-(hw + 6), -2), 0), (V(hw + 6, -2), 40), (V(0, hh + 5), 60)]
            elif d.get("rays"):   # 3D origin: in the widest gap between the drawn axis rays, preferably below
                cands = []
                for k in range(16):
                    a = 2 * math.pi * k / 16; u = V(math.cos(a), math.sin(a))
                    sep = min(math.acos(max(-1.0, min(1.0, float(np.dot(u, r))))) for r in d["rays"])
                    c = offset_center(V(0, 0) + u * 4, u, L.w, L.h, 0.5)
                    cands.append((c, 80 * max(0.0, 1 - sep / (math.pi / 3)) + (12 if u[1] > 0.2 else 0)))
            else:   # O: lower-left of the origin unless a label/dot sits there (curves through O are normal)
                cands = [(V(-(hw + 3), -(hh + 3)), 0), (V(hw + 3, -(hh + 3)), 70), (V(-(hw + 3), hh + 3), 90)]
            best = None
            for off, pen in cands:
                cst = cost_box(p + off, L, pen)
                if best is None or cst < best[0]: best = (cst, p + off)
            L.center = best[1]
        elif L.kind == "angle":
            best = None
            base = math.atan2(d["dir"][1], d["dir"][0]); sp = d.get("span", 0.5)
            for k in (0, 1, 2, 3, 5, 8):
                for da in (0.0, 0.3, -0.3):
                    u = V(math.cos(base + da * sp), math.sin(base + da * sp))
                    r = d["r"] + 2 + k * 3
                    c = offset_center(d["p"] + u * r, u, L.w, L.h, 0.5)
                    cst = cost_box(c, L, k * 14 + abs(da) * 20)
                    if best is None or cst < best[0]: best = (cst, c)
            L.center = best[1]
        elif L.kind in ("point", "free"):
            p = d["p"]
            R = 3.2 * STYLE["font"]
            g, gap = largest_gap_dir(obs, p, R)
            want = d.get("dir")
            if isinstance(want, str):
                g = DIRV[want]
            best = None
            ax = d.get("onaxis")
            if ax == "O" and not isinstance(want, str): g = unit(V(-1, -1)); want = "O"
            for k in range(32):
                a = 2 * math.pi * k / 32; u = V(math.cos(a), math.sin(a))
                dev = math.acos(np.clip(np.dot(u, g), -1, 1))
                if isinstance(want, str) and want != "O" and dev > math.pi / 3 + 1e-9: continue   # dir= is respected
                for gp, extra in ((2.0, 0), (5.0, 8), (9.0, 20)):
                    c = offset_center(p, u, L.w, L.h, gp)
                    if ax == "x" and not isinstance(want, str): extra += 30 * max(0.0, u[1] + 0.2)
                    if ax == "y" and not isinstance(want, str): extra += 14 * max(0.0, u[0] + 0.2)
                    if want == "O": extra += 90 * dev
                    cst = cost_box(c, L, extra + 12 * dev + (40 * dev if isinstance(want, str) else 0))
                    if best is None or cst < best[0]: best = (cst, c)
            L.center = best[1]
        elif L.kind == "segment":
            a, b = d["a"], d["b"]; m = (a + b) / 2; t = unit(b - a); n = V(-t[1], t[0])
            out = n if np.dot(m - center, n) >= 0 else -n
            best = None
            for s, pen in ((out, 0), (-out, 25)):
                for f in (0.5, 0.42, 0.58, 0.35, 0.65):
                    c = offset_center(a + (b - a) * f, s, L.w, L.h, 3)
                    cst = cost_box(c, L, pen + 30 * abs(f - 0.5))
                    if best is None or cst < best[0]: best = (cst, c)
            L.center = best[1]
        elif L.kind == "region":
            poly = d["poly"]
            from matplotlib.path import Path as MP
            mp = MP(poly)
            lo, hi = poly.min(0), poly.max(0)
            best = None
            for x in np.linspace(lo[0], hi[0], 25):
                for y in np.linspace(lo[1], hi[1], 25):
                    c = V(x, y)
                    if not mp.contains_point(c): continue
                    dmin = np.min(np.sqrt(((poly - c) ** 2).sum(1)))
                    cst = cost_box(c, L) - 3 * dmin
                    if best is None or cst < best[0]: best = (cst, c)
            L.center = best[1] if best else poly.mean(0)
        elif L.kind == "curve":
            best = None
            if d.get("foot") is not None and not isinstance(d.get("dir"), str):
                ft = d["foot"]; hw, hh = L.w / 2, L.h / 2
                for off, pen in ((V(0, -(hh + 5)), 0), (V(hw + 6, -(hh + 5)), 6), (V(-(hw + 6), -(hh + 5)), 6)):
                    cst = cost_box(ft + off, L, pen)
                    if best is None or cst < best[0]: best = (cst, ft + off)
                if best[0] < 60: L.center = best[1]; boxes[i] = (L.center, L.w, L.h); return
            at = d.get("at")
            for pl in d["pls"]:
                n = len(pl)
                if n < 2: continue
                closed = norm(pl[0] - pl[-1]) < 1e-3 * (1 + norm(pl[0]))
                seg = np.sqrt((np.diff(pl, axis=0) ** 2).sum(1)); s = np.r_[0, np.cumsum(seg)]; S = s[-1]
                isline = d.get("line", False)
                fr = np.linspace(0.0, 1.0, 41) if (closed or isline) else np.r_[np.linspace(0.0, 0.2, 9), np.linspace(0.45, 1.0, 23)]
                top_end = 1.0 if pl[-1][1] >= pl[0][1] - 1e-9 else 0.0
                for f in fr:
                    j = int(np.searchsorted(s, f * S)); j = min(max(j, 1), n - 1)
                    p = pl[j]; t = unit(pl[j] - pl[j - 1]); nn = V(-t[1], t[0])
                    for sgn in (1, -1):
                        u = nn * sgn
                        if f > 0.97 and not closed: u = unit(u + t * 0.8)
                        if f < 0.03 and not closed: u = unit(u - t * 0.8)
                        gps = ((7, 0), (12, 6), (20, 16)) if (not closed and not isline and (f > 0.97 or f < 0.03)) else ((4, 0), (10, 6), (20, 16))
                        for gp, gpen in gps:
                            c = offset_center(p, unit(u), L.w, L.h, gp)
                            if isline:
                                vert = abs(pl[-1][0] - pl[0][0]) < 0.25 * abs(pl[-1][1] - pl[0][1])
                                endness = min(f, 1 - f)
                                pref = 40 * endness + gpen + (12 * f if vert else 0)
                            else:
                                pref = (0 if closed else 45 * abs(top_end - f) + (0 if abs(top_end - f) < 0.5 else 0)) + gpen
                            if closed:
                                cen = pl.mean(0)
                                if np.dot(c - cen, u) < 0: pref += 30          # labels of closed curves sit outside
                            want = d.get("dir")
                            if isinstance(want, str):   # dir= on a curve: which side of the curve's bbox
                                g = DIRV[want]
                                lo, hi = pl.min(0), pl.max(0); mid = (lo + hi) / 2
                                pref += 60 * (1 - np.dot(unit(c - mid), g))
                            cst = cost_box(c, L, pref)
                            if best is None or cst < best[0]: best = (cst, c)
            L.center = best[1] if best else V(0, 0)
        boxes[i] = (L.center, L.w, L.h)
    for i in order: place(i)
    # refinement: re-place every movable label knowing where all the others went (fixes greedy-order crowding)
    for _ in range(3):
        for i in order:
            if labels[i].kind != "fixed": place(i)
    return labels

# ------------------------------------------------------------------ Penrose emission
def simplify(P, tol=0.25):
    """Douglas-Peucker in px: keeps Penrose programs small (WebAssembly local limits)."""
    P = np.asarray(P, float)
    if len(P) <= 3: return P
    keep = np.zeros(len(P), bool); keep[0] = keep[-1] = True
    stack = [(0, len(P) - 1)]
    while stack:
        i, j = stack.pop()
        if j <= i + 1: continue
        a, b = P[i], P[j]; d = b - a; L = norm(d)
        seg = P[i + 1:j]
        if L < 1e-9: dist = np.sqrt(((seg - a) ** 2).sum(1))
        else: dist = np.abs(d[0] * (seg[:, 1] - a[1]) - d[1] * (seg[:, 0] - a[0])) / L
        k = int(np.argmax(dist))
        if dist[k] > tol:
            m = i + 1 + k; keep[m] = True; stack += [(i, m), (m, j)]
    return P[keep]

def fmt(v): return ("%.3f" % v).rstrip("0").rstrip(".") if abs(v) > 5e-4 else "0"
def pt(p): return f"[{fmt(p[0])}, {fmt(p[1])}]"

def emit_penrose(panels_px, captions, etc=None):
    """One Fig object; every primitive is a field of it. Coordinates are px, y up."""
    allpts = []
    for (prims, pts, labels, dots, hol), off in panels_px:
        for p in prims: allpts += [q + off for q in p.pts]
        for L in labels:
            allpts += [L.center + off + V(sx * L.w / 2, sy * L.h / 2) for sx in (-1, 1) for sy in (-1, 1)]
    A = np.array(allpts) if allpts else np.zeros((1, 2))
    lo, hi = A.min(0) - 40, A.max(0) + 40
    if etc and any(etc): lo[1] -= 34
    if captions:
        lo[1] -= 34; lo[0] -= 30 if any(isinstance(c, tuple) and c[1] == "left" for c in captions if c) else 0
        hi[1] += 30 if any(isinstance(c, tuple) and c[1] == "top" for c in captions if c) else 0
    W, H = hi - lo; c = (lo + hi) / 2
    out = ["-- generated by kfig; coordinates in px (y up). Edit the .kfig spec, not this file.",
           "canvas {", f"  width = {int(math.ceil(W))}", f"  height = {int(math.ceil(H))}", "}", "", "forall Fig f {"]
    k = 0
    plain = []   # Hangul text: injected into the SVG after Penrose (Penrose's MathJax has no Hangul glyphs)
    def add(s):
        out.append("  " + s)
    for pi, ((prims, pts, labels, dots, hol), off) in enumerate(panels_px):
        sh = off - c
        for p in sorted(prims, key=lambda q: q.layer):
            if len(p.pts) > 3:
                if p.closed or p.fill:
                    p.pts = simplify(np.vstack([p.pts, p.pts[:1]]))[:-1] if len(p.pts) > 4 else p.pts
                else:
                    p.pts = simplify(p.pts)
            if not (p.fill and len(p.pts) >= 3) and len(p.pts) < 2: continue
            k += 1
            if p.fill and len(p.pts) >= 3:
                add(f"f.p{k} = Path {{ d: pathFromPoints(\"closed\", [{', '.join(pt(q + sh) for q in p.pts)}])")
                add(f"    fillColor: {p.fill}")
                add(f"    strokeColor: {p.stroke}")
                add(f"    strokeWidth: {fmt(p.width if p.width > 0.02 else 0)} }}")
            else:
                kind = "closed" if p.closed else "open"
                add(f"f.p{k} = Path {{ d: pathFromPoints(\"{kind}\", [{', '.join(pt(q + sh) for q in p.pts)}])")
                add(f"    fillColor: #00000000")
                add(f"    strokeColor: {p.stroke}")
                if p.dash: add(f"    strokeDasharray: \"{p.dash}\"")
                add(f"    strokeLinecap: \"round\"")
                add(f"    strokeWidth: {fmt(p.width)} }}")
        for q in dots:
            k += 1
            add(f"f.p{k} = Circle {{ center: ({fmt(q[0] + sh[0])}, {fmt(q[1] + sh[1])})")
            add(f"    r: {STYLE['dotr']}"); add("    fillColor: #000000"); add("    strokeWidth: 0 }")
        for q in hol:
            k += 1
            add(f"f.p{k} = Circle {{ center: ({fmt(q[0] + sh[0])}, {fmt(q[1] + sh[1])})")
            add(f"    r: {STYLE['dotr'] + 0.3}"); add("    fillColor: #ffffff"); add("    strokeColor: #000000")
            add(f"    strokeWidth: {STYLE['w']} }}")
        def eq(tex, x, y, fs, color):
            nonlocal k
            k += 1
            tex = tex.replace('"', "'")
            add(f"f.p{k} = Equation {{ string: \"{tex}\"")
            add(f"    center: ({fmt(x)}, {fmt(y)})"); add(f"    fontSize: \"{fs:.1f}px\""); add(f"    fillColor: {color} }}")
        for L in labels:
            if is_plain(L.tex):
                plain.append((L.tex, L.center[0] + sh[0], L.center[1] + sh[1], L.fs, L.color)); continue
            eq(L.tex, L.center[0] + sh[0], L.center[1] + sh[1], L.fs, L.color)
        if captions and captions[pi]:
            pp = [q for p in prims for q in p.pts]
            ymin = min(q[1] for q in pp) + sh[1] if pp else 0
            ymin = min([ymin] + [L.center[1] - L.h / 2 + sh[1] for L in labels])
            xs = [q[0] for q in pp]; xm = (min(xs) + max(xs)) / 2 + sh[0] if xs else sh[0]
            cap, where = captions[pi] if isinstance(captions[pi], tuple) else (captions[pi], "bottom")
            if where == "left" and cap:
                ys = [q[1] for q in pp] or [0]
                xl = min(xs + [L.center[0] - L.w / 2 for L in labels]) + sh[0]
                eq(cap, xl - 22, (min(ys) + max(ys)) / 2 + sh[1], STYLE['font'], "#000000")
            elif where == "top":
                ymax = max([q[1] for q in pp] + [L.center[1] + L.h / 2 for L in labels]) + sh[1]
                eq(cap, xm, ymax + 16, STYLE['font'], "#000000")
            elif cap:
                eq(cap, xm, ymin - 16, STYLE['font'], "#000000")
            if etc and etc[pi]:      # ⋮ under the last sequence panel (and under its caption when captions sit left)
                ys = [q[1] for q in pp] or [0]
                yb = min([ymin] + [min(ys) + sh[1]]) - (40 if where != "left" else 22)
                eq(r"\vdots", xm, yb, STYLE['font'], "#000000")
                if where == "left":
                    xl = min(xs + [L.center[0] - L.w / 2 for L in labels]) + sh[0]
                    eq(r"\vdots", xl - 22, yb, STYLE['font'], "#000000")
    # explicit paint order (Penrose otherwise reorders shapes): each shape above the previous one
    for i in range(2, k + 1):
        out.append(f"  f.p{i} above f.p{i - 1}")
    out.append("}")
    txt = "\n".join(out)
    return txt, plain, (W, H)

def inject_text(svg, plain, W, H):
    """Add plain-text labels (Hangul) to the Penrose SVG. Penrose canvas: origin at the centre, y up."""
    s = open(svg, encoding="utf-8").read()
    open(svg, "w", encoding="utf-8").write(inject_text_string(s, plain, W, H))

def inject_text_string(svg: str, plain, W, H) -> str:
    from xml.sax.saxutils import escape
    els = []
    for tex, x, y, fs, color in plain:
        els.append(f'<text x="{W / 2 + x:.2f}" y="{H / 2 - y + fs * 0.36:.2f}" font-family="SM3SSMyungJo, SM SMyungJo Std, NanumMyeongjo, Noto Serif CJK KR, serif" '
                   f'font-size="{fs:.1f}" fill="{color}" text-anchor="middle">{escape(tex)}</text>')
    i = svg.rfind("</svg>")
    if i < 0:
        return svg
    return svg[:i] + "\n".join(els) + svg[i:]

def build_scene_package(panels, name="fig"):
    """Compile solved panels to a Penrose trio (+ plain Hangul labels). No subprocess."""
    from .scene import Scene
    panels_px, captions = [], []
    xoff = 0.0; ybase = 0.0; prev = None
    scenes = [Scene(p) for p in panels]
    if len(scenes) > 1 and not any(getattr(sc, "unit_scale", None) for sc in scenes):
        # KICE sequence figures (R1, R2, …) are drawn at one common scale: the largest panel sets it
        # panels are solved separately (each with its own free scale): points named alike (A_1, B_1, O_1 …) tell how
        # their units relate, so the shared part is drawn the same size in every panel
        def pairs(sc0, sc):
            common = [k for k in sc0.points if k in sc.points]
            out = []
            for i in range(len(common)):
                for j in range(i + 1, len(common)):
                    d0 = norm(np.asarray(sc0.points[common[i]]) - sc0.points[common[j]])
                    d1 = norm(np.asarray(sc.points[common[i]]) - sc.points[common[j]])
                    if d0 > 1e-9 and d1 > 1e-9: out.append(d0 / d1)
            return out
        fac = [1.0]
        for sc in scenes[1:]:
            pr = pairs(scenes[0], sc); fac.append(float(np.median(pr)) if pr else 1.0)
        spans = []
        for sc, f in zip(scenes, fac):
            to_px(sc); spans.append(sc._span * f)
        ppu = STYLE["target"] / max(spans)
        for sc, f in zip(scenes, fac): sc._ppu = ppu * f
    for p, sc in zip(panels, scenes):
        prims, pts, labels, dots, hol = build_px(sc)
        layout(prims, pts, labels, dots, hol)
        allx = [q[0] for pr in prims for q in pr.pts] + [L.center[0] + s * L.w / 2 for L in labels for s in (-1, 1)]
        ally = [q[1] for pr in prims for q in pr.pts] + [L.center[1] + s * L.h / 2 for L in labels for s in (-1, 1)]
        allx = allx or [0]; ally = ally or [0]
        w0, w1 = min(allx), max(allx); h0, h1 = min(ally), max(ally)
        nxt = p.args.get("next")
        if prev is not None and isinstance(nxt, Name_) and nxt.id == "down":
            off = V(prev[0] - prev[1] + (prev[1] - w0) * 0 + 0, 0)
            off = V(prev[2] - w0, prev[3] - h1 - 46)
        else:
            off = V(xoff - w0, ybase - (h0 + h1) / 2 * 0)
        xoff = max(xoff, off[0] + w1 + 40)
        prev = (off[0] + w1, 0, off[0] + w0, off[1] + h0)
        panels_px.append(((prims, pts, labels, dots, hol), off))
        cap = p.args.get("caption")
        ca = p.args.get("caption_at")
        where = ca.id if isinstance(ca, Name_) else "bottom"
        captions.append((cap.v, where) if cap is not None and hasattr(cap, "v") else None)
    if not any(captions): captions = None
    etc = [bool(getattr(p.args.get("etc"), "id", "") in ("true", "True")) for p in panels]
    if captions is None and any(etc): captions = [("", "bottom")] * len(panels)
    style, plain, (CW, CH) = emit_penrose(panels_px, captions, etc)
    return {
        "domain": "type Fig\n",
        "substance": "Fig fig\n",
        "style": style,
        "variation": "kfig",
        "plain": [{"tex": t, "x": float(x), "y": float(y), "fs": float(fs), "color": c} for t, x, y, fs, c in plain],
        "canvasWidth": float(CW),
        "canvasHeight": float(CH),
        "name": name,
    }

def render(panels, outdir, name="fig", png=True):
    os.makedirs(outdir, exist_ok=True)
    pkg = build_scene_package(panels, name=name)
    style, plain = pkg["style"], pkg["plain"]
    CW, CH = pkg["canvasWidth"], pkg["canvasHeight"]
    plain_tuples = [(p["tex"], p["x"], p["y"], p["fs"], p["color"]) for p in plain]
    open(os.path.join(outdir, f"{name}.domain"), "w").write("type Fig\n")
    open(os.path.join(outdir, f"{name}.substance"), "w").write("Fig fig\n")
    open(os.path.join(outdir, f"{name}.style"), "w").write(style)
    trio = {"substance": f"{name}.substance", "style": [f"{name}.style"], "domain": f"{name}.domain", "variation": "kfig"}
    json.dump(trio, open(os.path.join(outdir, f"{name}.trio.json"), "w"))
    svg = os.path.join(outdir, f"{name}.svg")
    r = subprocess.run(["node", f"{TOOLS}/node_modules/.bin/roger", "trio", f"{name}.trio.json", "-o", f"{name}.svg"],
                       cwd=outdir, capture_output=True, text=True, timeout=240)
    if r.returncode != 0:
        raise RuntimeError("Penrose (roger) failed:\n" + (r.stderr or r.stdout)[-2000:])
    if plain_tuples:
        inject_text(svg, plain_tuples, CW, CH)
    if png:
        pngp = os.path.join(outdir, f"{name}.png")
        r = subprocess.run(["node", f"{TOOLS}/svg2png.mjs", svg, pngp], capture_output=True, text=True, timeout=120)
        if r.returncode != 0: raise RuntimeError("svg->png failed: " + r.stderr[-1000:])
        subprocess.run(["python3", f"{TOOLS}/trim.py", pngp], capture_output=True)
        return pngp
    return svg
