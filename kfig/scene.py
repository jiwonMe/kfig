"""Turn a solved panel into px primitives + placed labels (KICE house style)."""
from __future__ import annotations
import math, os, re
import numpy as np
from . import runtime
from .shapely_robust import is_pyodide
from . import geom as G
from .geom import GeoFail, V, norm, unit
from .lang import Call, Name, Str, Num
from .model import _ispt, _isnum, PointSeq, split_seq, is_point_name
from .errors import KFigError

STYLE = dict(target=300.0, font=16.0, w=1.1, axis=0.6, guide_dash="3.5,2.5", bold=2.4, thick=1.8, thin=0.8, dash="5,3.5", dot="1.4,2.6",
             fill="#dcdcdc", dark="#a8a8a8", black="#000000", dotr=2.6, arc=10.0, right=8.0)

class Prim:
    def __init__(self, pts, closed=False, width=None, dash=None, fill=None, stroke=STYLE["black"], layer=1, kind="path"):
        self.pts = np.asarray(pts, float); self.closed = closed
        self.width = STYLE["w"] if width is None else width
        self.dash, self.fill, self.stroke, self.layer, self.kind = dash, fill, stroke, layer, kind
        self.obstacle = True

class Label:
    def __init__(self, tex, kind, data, fs=None, color=STYLE["black"]):
        self.tex, self.kind, self.data = tex, kind, data
        self.fs = fs or STYLE["font"]; self.color = color
        self.w, self.h = tex_size(tex, self.fs)
        self.center = None

def is_plain(tex):
    """Text with Hangul is set as plain text (MathJax has no Hangul glyphs): 앞면, 1번째 자리, …"""
    return any("\uac00" <= ch <= "\ud7a3" for ch in tex)

def tex_size(tex, fs):
    if is_plain(tex):
        w = sum(1.0 if "\uac00" <= ch <= "\ud7a3" else 0.55 for ch in tex) * fs
        return w, fs * 1.25
    t = re.sub(r"\\(mathrm|text|mathit|mathbf|operatorname)\{([^{}]*)\}", r"\2", tex)
    frac = "\\frac" in t or "\\dfrac" in t
    if frac:
        ms = re.findall(r"\\d?frac\{((?:[^{}]|\{[^{}]*\})*)\}\{((?:[^{}]|\{[^{}]*\})*)\}", t)
        mac = lambda z: re.sub(r"\\[A-Za-z]+", "x", z)
        inner = sum(max(len(re.sub(r"[_^{}\\]", "", mac(a))), len(re.sub(r"[_^{}\\]", "", mac(b)))) for a, b in ms) if ms else 2
        rest_t = re.sub(r"\\d?frac\{(?:[^{}]|\{[^{}]*\})*\}\{(?:[^{}]|\{[^{}]*\})*\}", "", t)
        rest_t = re.sub(r"\\(pi|theta|alpha|beta|gamma|omega|log|sin|cos|tan|sqrt|left|right|cdot|times|le|ge)", "x", rest_t)
        rest = len(re.sub(r"[\\{} ]", "", rest_t))      # a macro such as \pi is one glyph wide
        t_len = inner * 0.8 + rest
    else:
        sub = re.findall(r"[_^]\{([^{}]*)\}|[_^](\w)", t)
        t2 = re.sub(r"[_^]\{([^{}]*)\}|[_^](\w)", "", t)
        t2 = re.sub(r"\\(pi|theta|alpha|beta|gamma|omega|log|sin|cos|tan|sqrt|left|right|cdot|times|le|ge)", "x", t2)
        t2 = re.sub(r"[\\{} ]", "", t2)
        t_len = len(t2) + 0.65 * sum(len(a or b) for a, b in sub)
    w = max(0.62 * fs * t_len, 0.5 * fs) + 2
    h = (1.9 if frac else 1.05) * fs
    return w, h

def point_tex(name):
    m = re.match(r"^([A-Z])(?:_?([0-9]+)|_([A-Za-z0-9]+))?('*)$", name)
    if not m: return name
    s = r"\mathrm{%s}" % m.group(1)
    sub = m.group(2) or m.group(3)
    if sub: s += "_{%s}" % sub
    if m.group(4): s += m.group(4)
    return s

def fmt_num(v):
    if abs(v - round(v)) < 1e-9: return str(int(round(v)))
    return ("%.2f" % v).rstrip("0")

# ------------------------------------------------------------------ projection
class Proj:
    """Parallel projection 3D -> 2D as a 2x3 matrix M.
    oblique (KICE default): x right (optionally tilted by xangle), y receding at `angle` with scale `depth`, z up.
    view=orth: orthographic camera at azimuth `azim` (deg, 0 = looking along +y) and elevation `elev` (deg) —
    spheres stay circles."""
    def __init__(self, panel):
        a = panel.args
        self.dim = panel.dim
        ev = lambda k, d: float(panel.E.ev(a[k], {})) if k in a else d
        view = a.get("view")
        view = getattr(view, "id", None) or getattr(view, "v", None)
        if view == "orth":
            az, el = math.radians(ev("azim", -25.0)), math.radians(ev("elev", 20.0))
            f = V(math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), -math.sin(el))   # forward, away from viewer
            r = V(math.cos(az), -math.sin(az), 0.0)
            u = np.cross(r, f)
            if u[2] < 0: u = -u
            self.M = np.array([r, u]); self._w = unit(f)
        elif view == "coord":
            # KICE 좌표공간 picture: x toward the viewer (drawn to the lower left), y to the right, z up
            ang = ev("angle", 35.0) * math.pi / 180; k = ev("depth", 0.6)
            self.M = np.array([[-k * math.cos(ang), 1.0, 0.0], [-k * math.sin(ang), 0.0, 1.0]])
            w = unit(np.cross(self.M[0], self.M[1]))
            if w[0] > 0: w = -w                                  # farther = toward -x
            self._w = w
        else:
            ang = ev("angle", 40.0) * math.pi / 180; k = ev("depth", 0.5); tx = ev("xangle", 0.0) * math.pi / 180
            self.M = np.array([[math.cos(tx), k * math.cos(ang), 0.0], [math.sin(tx), k * math.sin(ang), 1.0]])
            w = np.cross(self.M[0], self.M[1]); w = unit(w)
            if w[1] < 0: w = -w
            self._w = w
        # schematic stretch (KICE draws solids over graphs not to scale): xscale/yscale/zscale multiply each axis
        D = np.array([ev("xscale", 1.0), ev("yscale", 1.0), ev("zscale", 1.0)])
        if not np.allclose(D, 1.0):
            self.M = self.M * D[None, :]
            w2 = self._w / D; w2 = unit(w2)
            # keep the 'farther' sense: w2 must still be the null direction pointing away from the viewer
            self._w = w2
    def __call__(self, p):
        p = np.asarray(p, float)
        if len(p) == 2: return p
        return self.M @ p
    @property
    def w(self):  # 3D direction that projects to a point; increasing = farther from the viewer
        return self._w

class SphereOcc:
    """A sphere hides what is behind it: q is hidden if the ray from q toward the viewer enters the sphere."""
    def __init__(self, c, r, proj):
        self.c, self.r, self.proj = np.asarray(c, float), float(r), proj
    def hidden(self, q, eps, full=False):
        # KICE draws spheres transparent for the figure's own lines: only curves ON the sphere are dashed on its back
        # half. Coordinate axes (full=True) are hidden wherever the sphere covers them.
        w = self.proj.w; d = q - self.c
        if not full:
            if abs(norm(d) - self.r) > 2e-3 * self.r: return False
            return float(np.dot(d, w)) > 1e-3 * self.r
        if norm(d) < self.r * (1 - 1e-6): return True
        b = float(np.dot(d, w)); cc = float(np.dot(d, d)) - self.r ** 2
        disc = b * b - cc
        if disc <= 0: return False
        t = b + math.sqrt(disc)      # the ray q - t w meets the sphere at t = b ± sqrt(disc)
        return t > max(eps, 1e-6 * self.r) * 3

class SheetOcc:
    """An opaque planar sheet (`polygon(...) sheet`): KICE pictures of intersecting planes dash whatever lies
    behind a plane as seen by the viewer. Curves lying in the sheet's own plane are never hidden by it."""
    def __init__(self, pts, proj):
        P = np.array([np.asarray(p, float) for p in pts]); self.P3 = P; self.proj = proj
        c = P.mean(0); n = np.zeros(3)
        for i in range(len(P)): n += np.cross(P[i] - c, P[(i + 1) % len(P)] - c)
        self.n = n / (norm(n) + 1e-15); self.c = c
        e1 = unit(P[1] - P[0]); e2 = np.cross(self.n, e1)
        self.e = (e1, e2); self.poly2 = [(float(np.dot(p - c, e1)), float(np.dot(p - c, e2))) for p in P]
        self.size = float(max(norm(p - c) for p in P))
    def _inside(self, x):
        u = (float(np.dot(x - self.c, self.e[0])), float(np.dot(x - self.c, self.e[1])))
        ins = False; poly = self.poly2
        for i in range(len(poly)):
            (x1, y1), (x2, y2) = poly[i], poly[(i + 1) % len(poly)]
            if (y1 > u[1]) != (y2 > u[1]) and u[0] < x1 + (u[1] - y1) * (x2 - x1) / (y2 - y1 + 1e-300): ins = not ins
        return ins
    def hidden(self, q, eps, full=False):
        w = self.proj.w; dq = float(np.dot(self.n, q - self.c))
        if abs(dq) < 2e-3 * self.size: return False
        den = float(np.dot(self.n, w))
        if abs(den) < 1e-12: return False
        t = dq / den                                  # q - t w lies in the sheet's plane
        if t <= max(eps, 1e-6 * self.size) * 3: return False
        return self._inside(q - t * w)

# ------------------------------------------------------------------ occluders (convex solids)
class Occluder:
    def __init__(self, verts, proj):
        from scipy.spatial import ConvexHull
        P = np.array(verts, float)
        hull = ConvexHull(P)
        c = P.mean(0)
        self.tris = []
        for s in hull.simplices:
            a, b, d = P[s[0]], P[s[1]], P[s[2]]
            n = np.cross(b - a, d - a); n = n / (norm(n) + 1e-15)
            if np.dot(n, a - c) < 0: n = -n
            self.tris.append((a, b, d, n))
        self.proj = proj
        self.P = P; self.hull = hull
    def hidden(self, q, eps, full=False):
        w = self.proj.w
        q2 = self.proj(q)
        for a, b, d, n in self.tris:
            if np.dot(n, w) >= -1e-9: continue           # back face
            den = np.dot(w, n)
            t = np.dot(q - a, n) / den
            if t <= eps: continue                          # q is on/in front of this face
            if _in_tri(q2, self.proj(a), self.proj(b), self.proj(d)):
                return True
        return False
    def edges(self, sharp_only=True):
        """Edges between non-coplanar hull facets (the drawn edges of a polyhedron)."""
        eq = self.hull.equations
        from collections import defaultdict
        em = defaultdict(list)
        for fi, s in enumerate(self.hull.simplices):
            for i in range(3):
                e = tuple(sorted((s[i], s[(i + 1) % 3]))); em[e].append(fi)
        out = []
        for e, fs in em.items():
            if len(fs) == 2 and np.allclose(eq[fs[0]], eq[fs[1]], atol=1e-6): continue
            out.append((self.P[e[0]], self.P[e[1]]))
        return out

def _in_tri(p, a, b, c):
    def s(p1, p2, p3): return (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1])
    d1, d2, d3 = s(p, a, b), s(p, b, c), s(p, c, a)
    neg = (d1 < -1e-9) or (d2 < -1e-9) or (d3 < -1e-9)
    pos = (d1 > 1e-9) or (d2 > 1e-9) or (d3 > 1e-9)
    return not (neg and pos)

# ------------------------------------------------------------------ build scene
class Scene:
    def __init__(self, panel):
        self.panel = panel
        self.env = panel.env
        self.proj = Proj(panel)
        self.prims, self.labels = [], []
        self.points = {}      # name -> math 2D (projected)
        self.hidden_names, self.dots, self.hollows = set(), [], []
        self.label_override = {}; self.label_dir = {}
        self.occ = []
        self.math_items = []  # (kind, data) in math coords, transformed to px at the end
        self.assets = []      # illustration assets, laid out in a row after the geometry
        self.build()

    def P(self, p): return self.proj(p)

    def build(self):
        pnl, env = self.panel, self.env
        E = pnl.E
        # annotations that affect points
        for st in pnl.annots:
            c = st.expr
            if c.fn == "hide":
                for a in c.args:
                    if isinstance(a, Name):
                        self.hidden_names |= set(split_seq(a.id) or [a.id])
        for k, v in env.items():
            if _ispt(v) and k[0].isupper() and is_point_name(k):
                self.points[k] = self.P(v)
        # occluders first (3D)
        draws = []
        for st in pnl.draws:
            val = self._value(st)
            draws.append((st, val))
            if isinstance(val, G.Sphere) and "hidden" not in st.mods:
                self.occ.append(SphereOcc(val.c, val.r, self.proj))
            if isinstance(val, G.Polygon) and "sheet" in st.mods and self.panel.dim == 3:
                self.occ.append(SheetOcc(val.pts, self.proj))
            if isinstance(val, G.Solid) and "hidden" not in st.mods:
                if val.kind == "hull": self.occ.append(Occluder(val.verts, self.proj))
                else:
                    c1, c2 = val.extra["c1"], val.extra["c2"]
                    vs = [c1.at(t) for t in np.linspace(0, 2 * math.pi, 64, endpoint=False)] + \
                         [c2.at(t) for t in np.linspace(0, 2 * math.pi, 64, endpoint=False)]
                    o = Occluder(vs, self.proj); o.own = id(val)   # curved solids are drawn transparent:
                    self.occ.append(o)                             # they only hide their own back rim
        self.ref3 = pnl._ref(env)
        self.axes = None
        for st, val in draws:
            if isinstance(val, G.Misc) and val.kind == "axes": self.axes = G.Misc("axes", dict(val.data))
        if self.axes is not None and pnl.dim == 2 and (self.axes.data["x"] is None or self.axes.data["y"] is None):
            self.auto_axes(draws)
        self._draw_vals = draws
        for st, val in draws:
            self.draw(st, val)
        if self.assets: self.layout_assets()
        for st in pnl.annots:
            self.annot(st)
        # point labels
        for name, p in self.points.items():
            if name in self.hidden_names: continue
            tex = self.label_override.get(name, point_tex(name))
            d = {"p": p, "name": name}
            if name in self.label_dir: d["dir"] = self.label_dir[name]
            if self.axes is not None and self.panel.dim == 2 and len(p) == 2:
                (x0, x1), (y0, y1) = self.view_box(); eps = 1e-3 * max(x1 - x0, y1 - y0)
                if abs(p[1]) < eps and abs(p[0]) > eps: d["onaxis"] = "x"     # KICE: below the x-axis
                elif abs(p[0]) < eps and abs(p[1]) > eps: d["onaxis"] = "y"   # KICE: left of the y-axis
                elif abs(p[0]) < eps and abs(p[1]) < eps: d["onaxis"] = "O"   # the origin: lower-left
            elif self.axes is not None and self.panel.dim == 3 and "dir" not in d and \
                    np.linalg.norm(np.asarray(p, float) - self.P(np.zeros(3))) < 1e-6:
                d["onaxis"] = "O"                                                # 3D origin: same convention
            self.labels.append(Label(tex, "point", d))
        if getattr(self, "_xsec_footprint", None) and getattr(self, "xsec_shadow", None) is None:
            self._hide_floor_lines_py()
        elif getattr(self, "xsec_shadow", None) is not None:
            try:
                self._hide_floor_lines()
            except Exception:
                pass

    def _value(self, st):
        e = st.expr
        if st.kind == "assign": return self.env.get(st.name)
        if isinstance(e, Call) and e.fn == "angle":
            pts = self._pts_args(e.args)
            return ("anglemark", pts)
        if isinstance(e, Call) and e.fn == "rightangle":
            return ("rightmark", self._pts_args(e.args))
        try:
            return self.panel.E.ev(e, self.env)
        except GeoFail as ex:
            raise KFigError(st.line, f"cannot draw: {ex}")
        except KFigError as ex:
            ex.line = ex.line or st.line; raise

    def _add_anglemark(self, pts, mods, tex):
        """angle(B, A, C) and label(angle(B, A, C), tex) describe ONE mark: merge them (the arc is drawn once
        and carries the label) instead of stacking a second arc at the vertex."""
        def same(q):
            return (np.allclose(np.asarray(q[1], float), np.asarray(pts[1], float))
                    and {tuple(np.round(np.asarray(x, float), 9)) for x in (q[0], q[2])}
                    == {tuple(np.round(np.asarray(x, float), 9)) for x in (pts[0], pts[2])})
        for i, it in enumerate(self.math_items):
            if it[0] == "anglemark" and same(it[1]) and (it[3] is None or tex is None):
                self.math_items[i] = ("anglemark", it[1], tuple(it[2]) + tuple(m for m in mods if m not in it[2]), it[3] if tex is None else tex)
                return
        self.math_items.append(("anglemark", pts, mods, tex))

    def _pts_args(self, args):
        out = []
        for a in args:
            v = self.panel.E.ev(a, self.env)
            out.extend(v if isinstance(v, PointSeq) else [v])
        return out

    def _thick_vertical_cuts(self):
        cuts = []
        for st in self.panel.stmts:
            if st.kind != "draw" or not isinstance(st.expr, Call) or st.expr.fn != "segment":
                continue
            if "thick" not in st.mods:
                continue
            try:
                pts = self._pts_args(st.expr.args)
                if len(pts) != 2:
                    continue
                a, b = np.asarray(pts[0], float), np.asarray(pts[1], float)
                if min(a.size, b.size) < 2 or abs(a[0] - b[0]) > 1e-5 * (1 + self.ref3):
                    continue
                cuts.append(float(a[0]))
            except Exception:
                pass
        return cuts

    # ---------------------------------------------------- styles
    def style(self, mods, default_dash=None):
        w = STYLE["w"]
        if "bold" in mods: w = STYLE["bold"]
        if "thick" in mods: w = STYLE["thick"]
        if "thin" in mods: w = STYLE["thin"]
        dash = default_dash
        if "dashed" in mods: dash = STYLE["dash"]
        if "dotted" in mods: dash = STYLE["dot"]
        if "solid" in mods: dash = None
        return w, dash

    def add_curve3(self, pts3, mods, closed=False, force=None, owner=None, full=False, width=None):
        """Draw a 3D polyline; straight lines lying in the floor z = 0 are remembered so a cross-section solid
        standing on the floor can hide them (see _hide_floor_lines)."""
        k0 = len(self.prims)
        self._add_curve3(pts3, mods, closed, force, owner, full, width)
        P3 = np.array([np.asarray(p, float) for p in pts3])
        if (len(P3) == 2 and P3.shape[1] == 3 and np.all(np.abs(P3[:, 2]) < 1e-3) and "dashed" not in mods
                and "bold" not in mods):
            for pr in self.prims[k0:]: pr.floor = True

    def _hide_floor_lines_py(self):
        from .shapely_robust import clip_line_footprint

        ring = getattr(self, "_xsec_footprint", None)
        if not ring or len(ring) < 3:
            return
        out = []
        for pr in self.prims:
            if not getattr(pr, "floor", False) or len(pr.pts) < 2:
                out.append(pr)
                continue
            for seg in clip_line_footprint(pr.pts, ring):
                if len(seg) < 2:
                    continue
                q = Prim([np.array(c) for c in seg], width=pr.width, dash=pr.dash, layer=getattr(pr, "layer", 1))
                q.floor = True
                out.append(q)
        self.prims[:] = out

    def _hide_floor_lines(self):
        """KICE 부피 figures: the floor lines x = k disappear where the solid stands in front of them."""
        from .shapely_robust import line_coords_after_difference, prep_shadow

        sh = prep_shadow(getattr(self, "xsec_shadow", None))
        if sh is None or sh.is_empty:
            return
        out = []
        for pr in self.prims:
            if not getattr(pr, "floor", False) or len(pr.pts) < 2:
                out.append(pr)
                continue
            for ring in line_coords_after_difference(pr.pts, sh):
                if len(ring) < 2:
                    continue
                q = Prim([np.array(c) for c in ring], width=pr.width, dash=pr.dash, layer=getattr(pr, "layer", 1))
                q.floor = True
                out.append(q)
        self.prims[:] = out

    def _add_curve3(self, pts3, mods, closed=False, force=None, owner=None, full=False, width=None):
        """Draw a 3D polyline with automatic hidden-line dashing against the solids."""
        w, dash = self.style(mods)
        if width is not None: w = width
        pts3 = [np.asarray(p, float) for p in pts3]
        if closed: pts3 = pts3 + [pts3[0]]
        dense = []
        for i in range(len(pts3) - 1):
            a, b = pts3[i], pts3[i + 1]
            n = max(2, int(norm(b - a) / (self.ref3 * 0.03)) + 1)
            for t in np.linspace(0, 1, n, endpoint=(i == len(pts3) - 2)):
                dense.append(a + t * (b - a))
        occ = [o for o in self.occ if getattr(o, "own", None) in (None, owner)]
        if not occ or "dashed" in mods or "solid" in mods or "dotted" in mods or "bold" in mods:
            # KICE draws emphasised (bold) cut figures solid even where they pass behind faces
            self.prims.append(Prim([self.P(p) for p in dense], width=w, dash=dash)); return
        eps = 1e-3 * self.ref3
        flags = [any(o.hidden(p, eps, full=full) for o in occ) for p in dense]
        # smooth isolated flips
        for i in range(1, len(flags) - 1):
            if flags[i - 1] == flags[i + 1] != flags[i]: flags[i] = flags[i - 1]
        run = [dense[0]]; cur = flags[0]
        for p, f in zip(dense[1:], flags[1:]):
            if f != cur:
                mid = (run[-1] + p) / 2; run.append(mid)
                self.prims.append(Prim([self.P(q) for q in run], width=w if not cur else min(w, STYLE["w"] * 0.9), dash=STYLE["dash"] if cur else None))
                run = [mid, p]; cur = f
            else:
                run.append(p)
        self.prims.append(Prim([self.P(q) for q in run], width=w if not cur else min(w, STYLE["w"] * 0.9), dash=STYLE["dash"] if cur else None))

    def line_extent(self, l):
        """KICE convention: a full line extends a little beyond the named points lying on it."""
        ts = [l.param(p) for p in self.env.values() if _ispt(p) and len(p) == len(l.p) and abs(l.dist(p)) < 1e-6 * (1 + self.ref3)]
        L = norm(l.d)
        if l.kind == "ray": ts.append(0.0)
        if len(ts) < 2: ts = ts + [0.0, 1.0]
        lo, hi = min(ts), max(ts)
        pad = 0.18 * max(hi - lo, self.ref3 / L)
        if l.kind == "ray": return l.p, l.p + (hi + pad) * l.d
        return l.p + (lo - pad) * l.d, l.p + (hi + pad) * l.d

    def draw(self, st, val):
        mods = st.mods
        if "hidden" in mods or val is None: return
        is3 = self.panel.dim == 3
        if isinstance(val, tuple) and val and val[0] == "anglemark":
            self._add_anglemark(val[1], mods, None); return
        if isinstance(val, tuple) and val and val[0] == "rightmark":
            self.math_items.append(("rightmark", val[1], mods)); return
        if _ispt(val) or _isnum(val) or isinstance(val, (G.Fn, G.Plane, str, PointSeq)): return
        w, dash = self.style(mods)
        fill = STYLE["dark"] if "dark" in mods else (STYLE["fill"] if "fill" in mods else None)
        if isinstance(val, G.Line):
            a, b = (val.p, val.q) if val.kind in ("segment", "vector") else self.line_extent(val)
            if self.axes is not None and val.kind in ("line", "ray") and not is3:
                pl = self._clip_to_view([a, b]); a, b = pl[0], pl[-1]
            if is3: self.add_curve3([a, b], mods)
            else: self.prims.append(Prim([a, b], width=w, dash=dash))
            want_arrow = val.kind == "vector" or "arrow" in mods
            if want_arrow and is3 and self.axes is not None and val.kind == "segment" and "arrow" in mods:
                o3, e3 = np.asarray(a, float), np.asarray(b, float)
                if abs(o3[0]) < 1e-5 and abs(e3[0]) < 1e-5 and abs(o3[2]) < 1e-2 and abs(e3[2]) < 1e-2:
                    want_arrow = False
            if want_arrow:
                self.math_items.append(("arrow", (self.P(a), self.P(b)), w))
            return
        if isinstance(val, G.Circle):
            pts = [val.at(t) for t in np.linspace(0, 2 * math.pi, 241)]
            if fill: self.prims.append(Prim([self.P(p) for p in pts], closed=True, width=0, fill=fill, layer=0))
            if is3:
                great = any(isinstance(o, SphereOcc) and np.allclose(o.c, val.c) and abs(o.r - val.r) < 1e-6 * max(1.0, o.r)
                            for o in self.occ)
                plain = not ({"bold", "thick"} & set(mods))
                # KICE draws a sphere's equator / great circle with a thin line (dashed behind the sphere)
                self.add_curve3(pts, mods, width=STYLE["thin"] if great and plain else None)
            else: self.prims.append(Prim(pts, closed=True, width=w, dash=dash))
            return
        if isinstance(val, G.Arc):
            pts = val.sample(120)
            if is3: self.add_curve3(pts, mods)
            else: self.prims.append(Prim(pts, width=w, dash=dash))
            return
        if isinstance(val, G.Polygon):
            pts = val.pts
            if fill: self.prims.append(Prim([self.P(p) for p in pts], closed=True, width=0, fill=fill, layer=0))
            if is3: self.add_curve3(pts, mods, closed=True)
            else: self.prims.append(Prim(pts, closed=True, width=w, dash=dash))
            return
        if isinstance(val, G.Region):
            pts = [p for piece in val.pieces for p in piece]
            sector = getattr(val, "sector", False)
            if fill or not sector:   # between()/region() denote shaded areas: filled by default
                self.prims.append(Prim([self.P(p) for p in pts], closed=True, width=0, fill=fill or STYLE["fill"], layer=0))
            if sector or "fill" not in mods and "dark" not in mods or "bold" in mods or "thick" in mods or "dashed" in mods:
                if is3: self.add_curve3(pts, mods, closed=True)
                else: self.prims.append(Prim(pts, closed=True, width=w, dash=dash))
            return
        if isinstance(val, (G.Graph, G.Implicit, G.PCurve)):
            view = self.view_box()
            for pl in G.polyline_curve(val, view, 500):
                if (not is3 and isinstance(val, G.Graph) and pl.shape[1] == 2
                        and (cuts := self._thick_vertical_cuts())):
                    xc = min((c for c in cuts if np.any(pl[:, 0] < c - 1e-6)), default=None)
                    if xc is not None:
                        pl = pl[pl[:, 0] <= xc - 2e-4]
                if is3 and pl.shape[1] == 2: pl = np.c_[pl, np.zeros(len(pl))]
                if is3 or pl.shape[1] == 3: self.add_curve3(list(pl), mods)
                else:
                    for piece in self._clip_runs(pl): self.prims.append(Prim(piece, width=w, dash=dash))
            if isinstance(val, G.Graph):
                self.math_items.append(("graphends", val, mods))
            return
        if isinstance(val, G.Sphere):
            w = self.proj.w
            sil = G.Circle(val.c, val.r, w)                       # silhouette: great circle facing the viewer
            pts = [self.P(sil.at(t)) for t in np.linspace(0, 2 * math.pi, 181)]
            M = self.proj.M
            if abs(float(np.dot(M[0], M[1]))) > 1e-9 or abs(norm(M[0]) - norm(M[1])) > 1e-9:
                # oblique view: a true parallel projection would give an ellipse, but KICE always draws a sphere
                # as a circle — centre P(c), radius r (the x-axis scale)
                c2 = self.P(val.c); rr = val.r * norm(M[:, 0])
                pts = [c2 + rr * V(math.cos(t), math.sin(t)) for t in np.linspace(0, 2 * math.pi, 181)]
            if "fill" in mods or "shade" in mods or "dark" in mods:
                # soft shading (KICE spheres are lightly shaded, darker toward the lower right)
                c2 = self.P(val.c); R = norm(pts[0] - c2)
                cols = ["#%02x%02x%02x" % ((v,) * 3) for v in np.linspace(0xd6, 0xfc, 14).astype(int)]
                for k, col in enumerate(cols):
                    f = 1 - k * 0.065; off = V(-0.22, 0.25) * R * (1 - f)
                    self.prims.append(Prim([c2 + off + (p - c2) * f for p in pts], closed=True, width=0, fill=col,
                                           stroke="#00000000", layer=0))
            wid = w_ if (w_ := self.style(mods)[0]) else STYLE["w"]
            # KICE union-of-spheres convention: the part of a sphere's outline that lies inside another sphere is
            # not on the visible surface and is drawn thin dashed; the rest stays solid.
            others = [o for o in self.occ if isinstance(o, SphereOcc)
                      and not (np.allclose(o.c, val.c) and abs(o.r - val.r) < 1e-9)]
            ts = np.linspace(0, 2 * math.pi, 181)
            ins = [any(norm(sil.at(t) - o.c) < o.r * (1 - 1e-4) for o in others) for t in ts]
            if not any(ins) or "dashed" in mods:
                self.prims.append(Prim(pts, closed=True, width=wid, dash=self.style(mods)[1] if "dashed" in mods else None))
                return
            if all(ins):
                self.prims.append(Prim(pts, closed=True, width=STYLE["axis"], dash=STYLE["guide_dash"])); return
            k0 = ins.index(False) if ins[0] else ins.index(True)
            order = list(range(k0, 181)) + list(range(1, k0 + 1))     # pts[0] == pts[180]
            run = [order[0]]
            for i in order[1:]:
                if ins[i] == ins[run[-1]]: run.append(i); continue
                run.append(i); self._sil_run(pts, run, ins[run[0]], wid); run = [i]
            if len(run) > 1: self._sil_run(pts, run, ins[run[0]], wid)
            return
        if isinstance(val, G.Misc) and val.kind == "xsec":
            self.misc_xsec(val.data, mods); return
        if isinstance(val, G.Solid):
            if val.kind == "hull":
                occ = [o for o in self.occ if isinstance(o, Occluder) and o.P.shape[0] == len(val.verts) and np.allclose(o.P, np.array(val.verts))]
                o = occ[0] if occ else Occluder(val.verts, self.proj)
                for a, b in o.edges(): self.add_curve3([a, b], mods)
            else:
                c1, c2 = val.extra["c1"], val.extra["c2"]
                for c in (c1, c2):
                    self.add_curve3([c.at(t) for t in np.linspace(0, 2 * math.pi, 181)], mods, owner=id(val))
                axis = unit(c2.c - c1.c); u = np.cross(axis, self.proj.w)
                u = unit(u) * c1.r
                for s in (1, -1):
                    self.add_curve3([c1.c + s * u, c2.c + s * u], mods, owner=id(val))
            return
        if isinstance(val, G.Misc):
            if val.kind == "asset":
                self.assets.append((st, val.data)); return
            getattr(self, "misc_" + val.kind)(val.data, mods); return
        raise KFigError(st.line, f"don't know how to draw a {type(val).__name__}")

    def auto_axes(self, draws):
        """axes() without ranges: fit the bounded content (points, circles, polygons, closed curves) + origin."""
        pts = [V(0, 0)] + [p for k, p in self.points.items()]
        view0 = self.panel.view_for(self.env)
        for st, v in draws:
            if isinstance(v, G.Circle): pts += [v.c + v.r * V(c, s) for c, s in ((1, 0), (-1, 0), (0, 1), (0, -1))]
            elif isinstance(v, G.Arc): pts += v.sample(40)
            elif isinstance(v, G.Polygon): pts += list(v.pts)
            elif isinstance(v, G.Line) and v.kind in ("segment", "vector"): pts += [v.p, v.q]
            elif isinstance(v, G.Region): pts += [q for piece in v.pieces for q in piece]
            elif isinstance(v, G.Graph) and v.lo is not None and v.hi is not None:
                xs = np.linspace(v.lo, v.hi, 200)
                with np.errstate(all="ignore"): ys = np.asarray(v.f(xs), float) * np.ones_like(xs)
                pts += [V(a, b) for a, b in zip(xs, ys) if np.isfinite(b)]
            elif isinstance(v, G.Implicit):
                (x0, x1), (y0, y1) = view0; big = ((x0 * 4, x1 * 4), (y0 * 4, y1 * 4))
                for pl in G.polyline_curve(v, big):
                    if len(pl) > 3 and norm(pl[0] - pl[-1]) < 1e-6 * (1 + norm(pl[0])) * 1e3: pts += list(pl)
        P = np.array(pts); lo, hi = P.min(0), P.max(0); span = hi - lo
        m = 0.14 * max(span.max(), 1e-6)
        d = self.axes.data
        if d["x"] is None: d["x"] = [lo[0] - m, hi[0] + m]
        if d["y"] is None: d["y"] = [lo[1] - m, hi[1] + m]

    # ---------------------------------------------------- views / clipping (axes mode)
    def view_box(self):
        if self.axes is not None and self.axes.data["x"] is not None:
            (x0, x1), (y0, y1) = self.axes.data["x"], self.axes.data["y"] or (-10, 10)
            return ((x0, x1), (y0, y1))
        return self.panel.view_for(self.env)

    def _clip_runs(self, pl):
        if self.axes is None: return [pl]
        (x0, x1), (y0, y1) = self.view_box()
        return [pl] if True else []

    def _clip_to_view(self, seg):
        (x0, x1), (y0, y1) = self.view_box()
        a, b = np.asarray(seg[0], float), np.asarray(seg[1], float)
        d = b - a; t0, t1 = -1e9, 1e9
        for i, (lo, hi) in enumerate(((x0, x1), (y0, y1))):
            if abs(d[i]) < 1e-12: continue
            ta, tb = (lo - a[i]) / d[i], (hi - a[i]) / d[i]
            t0, t1 = max(t0, min(ta, tb)), min(t1, max(ta, tb))
        if t0 > t1: return [a, b]
        return [a + t0 * d, a + t1 * d]

    def _sil_run(self, pts, idx, inside, wid):
        pl = [pts[i] for i in idx]
        if inside: self.prims.append(Prim(pl, width=STYLE["axis"], dash=STYLE["guide_dash"]))
        else: self.prims.append(Prim(pl, width=wid))

    # ---------------------------------------------------- misc drawables
    def misc_axes(self, d, mods):
        if self.panel.dim == 3:
            d = dict(d)
            xs_ = [v for _s, v in getattr(self, "_draw_vals", []) if isinstance(v, G.Misc) and v.kind == "xsec"]
            if xs_ and d.get("y") is not None:
                # KICE 부피 figures: the y-axis runs past the solid to the top of the picture
                top = -1e9
                for v in xs_:
                    for x in np.linspace(v.data["a"], v.data["b"], 25):
                        fy = float(v.data["f"](x))
                        shp = v.data.get("shape", "square"); hh = v.data.get("height")
                        if shp == "semicircle":
                            yz = [(fy / 2 + fy / 2 * math.cos(t), fy / 2 * math.sin(t)) for t in np.linspace(0, math.pi, 13)]
                        elif shp == "triangle": yz = [(fy / 2, fy * math.sqrt(3) / 2)]
                        elif shp == "righttriangle": yz = [(0.0, fy)]
                        elif shp == "rectangle":
                            hv = float(hh(x)) if callable(hh) else (fy / 2 if hh is None else float(hh)); yz = [(0.0, hv), (fy, hv)]
                        else: yz = [(0.0, fy), (fy, fy)]
                        for (yy, zz) in yz + [(fy, 0.0)]:
                            top = max(top, float(self.P(V(x, yy, zz))[1]))
                uy = float(self.P(V(0, 1, 0))[1] - self.P(V(0, 0, 0))[1])
                if uy > 1e-9:
                    need = top / uy * 1.1
                    if need > d["y"][1]: d["y"] = [d["y"][0], need]
            for i, key in enumerate("xyz"):
                rng = d.get(key)
                if rng is None: continue
                a = np.zeros(3); b = np.zeros(3); a[i] = rng[0]; b[i] = rng[1]
                self.add_curve3([a, b], set(), full=True, width=STYLE["axis"])     # axes are hidden inside solids/spheres
                self.math_items.append(("arrow", (self.P(a), self.P(b)), STYLE["axis"]))
                self.labels.append(Label(key, "axis", {"p": self.P(b), "dir": key}))
            if not any(n not in self.hidden_names and (n == "O" or np.linalg.norm(np.asarray(q, float) - self.P(np.zeros(3))) < 1e-6)
                       for n, q in self.points.items()):
                rays = []
                for i, key in enumerate("xyz"):
                    rng = d.get(key)
                    if rng is None: continue
                    e = np.zeros(3); e[i] = 1.0; u = self.P(e) - self.P(np.zeros(3))
                    if norm(u) < 1e-12: continue
                    u = u / norm(u)
                    if rng[1] > 0: rays.append(u)
                    if rng[0] < 0: rays.append(-u)
                self.labels.append(Label(r"\mathrm{O}", "origin", {"p": self.P(np.zeros(3)), "rays": rays}))
            return
        d = self.axes.data
        (x0, x1), (y0, y1) = d["x"], d["y"]
        self.prims.append(Prim([(x0, 0), (x1, 0)], width=STYLE["axis"]))
        self.prims.append(Prim([(0, y0), (0, y1)], width=STYLE["axis"]))
        self.math_items.append(("arrow", (V(x0, 0), V(x1, 0)), STYLE["axis"]))
        self.math_items.append(("arrow", (V(0, y0), V(0, y1)), STYLE["axis"]))
        self.labels.append(Label("x", "axis", {"p": V(x1, 0), "dir": "x"}))
        self.labels.append(Label("y", "axis", {"p": V(0, y1), "dir": "y"}))
        if "O" not in self.points:
            self.labels.append(Label(r"\mathrm{O}", "origin", {"p": V(0, 0)}))

    def layout_assets(self):
        """Assets sit left-to-right on a common centre line, each with its caption underneath (A, B, …)."""
        from . import assets as AS
        x = 0.0
        for st, d in self.assets:
            A = AS.Art(Prim, Label, STYLE)
            try:
                AS.ASSETS[d["fn"]](A, *d["args"], **d["kw"])
            except TypeError as ex:
                raise KFigError(st.line, f"{d['fn']}(): {ex}".replace("() got", " got"),
                                hint="see the Illustrations section of the reference for the arguments")
            lo, hi = A.bbox()
            sh = V(x - lo[0], -(lo[1] + hi[1]) / 2)
            for p in A.prims:
                p.pts = p.pts + sh; self.prims.append(p)
            for L in A.labels:
                L.data["p"] = L.data["p"] + sh; self.labels.append(L)
            if d.get("caption") is not None:
                cap = d["caption"]; cap = cap if (str(cap).startswith("\\") or AS.HANGUL(cap)) else r"\mathrm{%s}" % cap
                self.labels.append(Label(cap, "fixed", {"p": V(x + (hi[0] - lo[0]) / 2, lo[1] + sh[1] - 0.55)}))
            x += (hi[0] - lo[0]) + 1.0
        if not self.points and self.axes is None and all(isinstance(v, G.Misc) for _, v in self._draw_vals):
            self.unit_scale = 40.0   # illustrations: fixed size per unit (a ball is ~40 px), not fit-to-300px

    def _pyodide_xsec_footprint(self, S):
        from .shapely_robust import convex_hull_ring

        pts = [self.P(p) for Sk in S for p in Sk]
        ring = convex_hull_ring(pts)
        self._xsec_footprint = ring if len(ring) >= 3 else None
        return self._xsec_footprint

    def misc_xsec(self, d, mods):
        """Solid with known cross-sections (미적분 부피): base region 0 <= y <= f(x), a <= x <= b in the floor z = 0,
        sections perpendicular to the x-axis of the given shape. Drawn KICE style: light-gray surfaces, the end
        sections and the `at=` sections outlined, chosen sections darker."""
        f, a, b, shape = d["f"], d["a"], d["b"], d["shape"]
        h = d.get("height")
        def sec(x, n=24):
            y = float(f(x))
            if shape == "square": return [V(x, 0, 0), V(x, y, 0), V(x, y, y), V(x, 0, y)]
            if shape == "rectangle":
                hh = float(h(x)) if callable(h) else (y / 2 if h is None else float(h))
                return [V(x, 0, 0), V(x, y, 0), V(x, y, hh), V(x, 0, hh)]
            if shape == "triangle": return [V(x, 0, 0), V(x, y, 0), V(x, y / 2, y * math.sqrt(3) / 2)]
            if shape == "righttriangle": return [V(x, 0, 0), V(x, y, 0), V(x, 0, y)]
            if shape == "semicircle":
                return [V(x, y / 2 + y / 2 * math.cos(t), y / 2 * math.sin(t)) for t in np.linspace(0, math.pi, n)]
            raise KFigError(None, f"crosssection(shape={shape}): use square, rectangle (height=), triangle, righttriangle, semicircle")
        nx = max(56, min(96, int(48 + 28 * (b - a))))
        xs = np.linspace(a, b, nx)
        w3 = np.asarray(self.proj.w, float)                    # away from the viewer
        S = [sec(x) for x in xs]
        m = len(S[0]); closed_sec = True
        def outward(q0, q1, q2, cen):
            n = np.cross(q1 - q0, q2 - q0)
            mid = (q0 + q1 + q2) / 3
            return n if np.dot(n, mid - cen) >= 0 else -n
        # facing of every side strip (k, i): the face between vertex curves i and i+1 over [x_k, x_k+1]
        front = np.zeros((len(xs) - 1, m), bool)
        for k in range(len(xs) - 1):
            cen = np.mean(S[k], 0)
            for i in range(m):
                q0, q1, q2 = S[k][i], S[k + 1][i], S[k][(i + 1) % m]
                if norm(np.cross(q1 - q0, q2 - q0)) < 1e-12: continue
                nrm = outward(q0, q1, q2, cen); nz = nrm[2] / (norm(nrm) + 1e-15)
                # KICE draws these solids seen from above: upward surfaces are always seen, the floor never
                front[k, i] = True if nz > 0.6 else False if nz < -0.35 else np.dot(nrm, w3) < 0
        light, endc, darkc = "#e6e6e6", "#d4d4d4", "#a8a8a8"
        for k in range(len(xs) - 1):                            # visible side faces, light gray (one band per run)
            i = 0
            while i < m:
                if not front[k, i]: i += 1; continue
                j = i
                while j + 1 < m and front[k, j + 1]: j += 1
                band = [S[k][q % m] for q in range(i, j + 2)] + [S[k + 1][q % m] for q in range(j + 1, i - 1, -1)]
                self.prims.append(Prim([self.P(p) for p in band], closed=True, width=0.35, fill=light, stroke=light, layer=0))
                i = j + 1
        shadow = None
        if is_pyodide():
            self.xsec_shadow = None
            self._pyodide_xsec_footprint(S)
        else:
            from .shapely_robust import prep_shadow, robust_polygon, safe_unary_union

            polys = []
            for k in range(len(xs) - 1):
                for i in range(m - (0 if closed_sec and shape != "semicircle" else 1)):
                    quad = [self.P(S[k][i]), self.P(S[k + 1][i]), self.P(S[k + 1][(i + 1) % m]), self.P(S[k][(i + 1) % m])]
                    pg = robust_polygon(quad)
                    if pg is not None:
                        polys.append(pg)
            for x0 in (a, b):
                pg = robust_polygon([self.P(p) for p in sec(x0)])
                if pg is not None:
                    polys.append(pg)
            try:
                shadow = safe_unary_union(polys)
                if shadow is not None:
                    shadow = prep_shadow(shadow)
                    old = getattr(self, "xsec_shadow", None)
                    try:
                        self.xsec_shadow = shadow if old is None else safe_unary_union([old, shadow])
                    except Exception:
                        self.xsec_shadow = shadow
            except Exception:
                pass
        cap_front = {a: float(np.dot(V(-1, 0, 0), w3)) < 0, b: float(np.dot(V(1, 0, 0), w3)) < 0}
        for x0 in (a, b):                                       # end sections
            if cap_front[x0]:
                self.prims.append(Prim([self.P(p) for p in sec(x0)], closed=True, width=0, fill=endc, stroke="#00000000", layer=0))
        if d.get("lines", True):                                # the lines x = a and x = b across the floor
            ymax = max(float(f(x)) for x in xs)
            for x0 in (a, b):
                pr = Prim([self.P(V(x0, -0.45 * ymax, 0)), self.P(V(x0, 2.0 * ymax, 0))], width=STYLE["w"], layer=2)
                pr.floor = True; self.prims.append(pr)
        for x0 in d.get("at") or []:                            # chosen sections: dark, outlined (seen through the solid)
            self.prims.append(Prim([self.P(p) for p in sec(x0)], closed=True, width=STYLE["w"], fill=darkc, layer=1))
        def stroke_runs(pts, vis):
            run = [pts[0]]; cur = vis[0]
            for p, v in zip(pts[1:], vis[1:] + [vis[-1]]):
                run.append(p)
                if v != cur:
                    self.prims.append(Prim([self.P(q) for q in run], width=STYLE["w"] if cur else STYLE["w"] * 0.8,
                                           dash=None if cur else STYLE["dash"], layer=2)); run = [p]; cur = v
            if len(run) > 1:
                self.prims.append(Prim([self.P(q) for q in run], width=STYLE["w"] if cur else STYLE["w"] * 0.8,
                                       dash=None if cur else STYLE["dash"], layer=2))
        if shape != "semicircle":
            for i in range(m):                                  # edges swept along x by the section's vertices
                vis = [bool(front[k, i] or front[k, (i - 1) % m]) for k in range(len(xs) - 1)]
                stroke_runs([S[k][i] for k in range(len(xs))], vis)
            for x0, kk in ((a, 0), (b, len(xs) - 2)):           # outlines of the end sections
                P0 = sec(x0)
                for i in range(m):
                    v = cap_front[x0] or bool(front[kk, i])
                    stroke_runs([P0[i], P0[(i + 1) % m]], [v])
        else:
            for i in (0, m - 1):                                # the two floor edges
                stroke_runs([S[k][i] for k in range(len(xs))], [True] * (len(xs) - 1))
            top = []                                            # silhouette of the tube: highest points on the page
            # the tube's outline on the page = boundary of the union of the projected surface (the envelope of the
            # sections), drawn solid
            if (
                shadow is not None
                and not shadow.is_empty
                and not is_pyodide()
            ):
                for g in getattr(shadow, "geoms", [shadow]):
                    ext = np.array(g.exterior.coords)
                    self.prims.append(Prim(ext, closed=True, width=STYLE["w"], layer=2))
            else:
                for Sk in S:
                    P2 = [self.P(p) for p in Sk]; j = int(np.argmax([q[1] for q in P2])); top.append(Sk[j])
                stroke_runs(top, [True] * (len(top) - 1))
            def inside(r):                                      # r strictly inside the half-tube
                if not (a < r[0] < b): return False
                y = float(f(r[0])); rr = y / 2
                return r[2] > 1e-6 and (r[1] - rr) ** 2 + r[2] ** 2 < (rr * 0.995) ** 2
            span = (b - a) + 2 * max(float(f(x)) for x in xs)
            def behind(q):                                      # the ray toward the viewer passes through the solid
                return any(inside(q - t * w3) for t in np.linspace(0.01, 1.0, 60) * span)
            for x0, kk in ((a, 0), (b, len(xs) - 2)):
                P0 = sec(x0, n=48)
                # an end cap's arc is dashed where the tube stands between it and the viewer
                vis = [not behind((P0[i] + P0[i + 1]) / 2) for i in range(len(P0) - 1)]
                stroke_runs(list(P0), vis)                      # one run per visibility change (dashes continue)
                stroke_runs([P0[-1], P0[0]], [True])

    def misc_grid(self, d, mods):
        s = d["step"]
        for i in range(d["nx"] + 1): self.prims.append(Prim([(i * s, 0), (i * s, d["ny"] * s)]))
        for j in range(d["ny"] + 1): self.prims.append(Prim([(0, j * s), (d["nx"] * s, j * s)]))

    def misc_roundtable(self, d, mods):
        n, r = d["n"], d["r"]
        self.prims.append(Prim([V(r * math.cos(t), r * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 241)], closed=True))
        off = math.pi / 2 if n % 2 else math.pi / 2 - math.pi / n   # odd: a seat at the top; even: a flat pair on top
        for k in range(n):
            t = off + 2 * math.pi * k / n; c = 1.42 * r * V(math.cos(t), math.sin(t)); rr = 0.26 * r
            self.prims.append(Prim([c + rr * V(math.cos(s), math.sin(s)) for s in np.linspace(0, 2 * math.pi, 97)], closed=True,
                                   fill="#ffffff" if d.get("seats") == "white" else "#d4d4d4"))

    def misc_bag(self, d, mods):
        ctrl = [(-0.55, 4.55), (-1.7, 4.05), (-2.85, 2.9), (-3.15, 1.2), (-2.75, -0.15), (-1.4, -0.75), (0, -0.82),
                (1.4, -0.75), (2.75, -0.15), (3.15, 1.2), (2.85, 2.9), (1.7, 4.05), (0.55, 4.55)]
        body = catmull(ctrl, 14)
        self.prims.append(Prim(body, width=STYLE["w"]))
        # neck: gathered cloth above a tie
        fan = [(-0.5, 4.6)]
        for k in range(7):
            x = -0.5 - 0.9 * math.sin(math.pi * (k + 0.5) / 7) * 0 - 0.75 + 1.5 * (k + 0.5) / 7 * 1.0
            fan += [(-0.95 + 1.9 * k / 6, 5.45 + 0.1 * (k % 2)), (-0.75 + 1.5 * (k + 0.5) / 7, 4.95)]
        fan = fan[:-1] + [(0.5, 4.6)]
        self.prims.append(Prim(fan, width=STYLE["w"] * 0.8))
        self.prims.append(Prim([V(0.62 * math.cos(t), 4.62 + 0.16 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 61)], closed=True, width=STYLE["w"] * 1.3))
        rope = [(-0.7 - 0.25 * t * 4, 4.5 - t * 2.2 + 0.08 * math.sin(t * 25)) for t in np.linspace(0, 1, 40)]
        self.prims.append(Prim(rope, width=STYLE["w"] * 2.2, stroke="#777777"))
        nm = lambda v: str(int(v)) if float(v).is_integer() else str(v)
        balls = [(nm(v), False) for v in d["white"]] + [(nm(v), True) for v in d["black"]]
        n = len(balls)
        rows = {1: [1], 2: [2], 3: [3], 4: [2, 2], 5: [2, 3], 6: [3, 3], 7: [2, 3, 2], 8: [3, 3, 2], 9: [3, 3, 3],
                10: [3, 4, 3], 11: [3, 4, 4], 12: [4, 4, 4]}.get(n, [4] * (n // 4) + ([n % 4] if n % 4 else []))
        order = interleave(balls)
        k = 0; rr = 0.52
        ys = np.linspace(3.1, 0.15, len(rows)) if len(rows) > 1 else [1.6]
        for ri, cnt in enumerate(rows):
            xs = np.linspace(-(cnt - 1) * 0.68, (cnt - 1) * 0.68, cnt)
            for x in xs:
                if k >= n: break
                txt, black = order[k]; k += 1
                c = V(x + 0.18 * ((ri % 2) - 0.5), ys[ri])
                self.prims.append(Prim([c + rr * V(math.cos(s), math.sin(s)) for s in np.linspace(0, 2 * math.pi, 97)],
                                       closed=True, fill="#3a3a3a" if black else "#ffffff", width=STYLE["w"], layer=2))
                self.labels.append(Label(r"\mathrm{%s}" % txt, "fixed", {"p": c}, fs=STYLE["font"] * 0.95,
                                         color="#ffffff" if black else "#000000"))

    # ---------------------------------------------------- annotations
    def annot(self, st):
        c = st.expr; E = self.panel.E; env = self.env
        def ev(a): return E.ev(a, env)
        try:
            if c.fn == "hide": return
            if c.fn in ("dot", "hollow"):
                for a in c.args:
                    v = ev(a)
                    for p in (v if isinstance(v, PointSeq) else [v]):
                        (self.dots if c.fn == "dot" else self.hollows).append(self.P(p))
                return
            if c.fn == "label":
                tgt, tex = c.args[0], ev(c.args[1]) if len(c.args) > 1 else None
                if not isinstance(tex, str): tex = fmt_num(float(tex))
                kw = {k: (v.id if isinstance(v, Name) and v.id in ("left", "right", "top", "bottom", "topleft", "topright", "bottomleft", "bottomright", "above", "below") else ev(v)) for k, v in c.kw.items()}
                if isinstance(tgt, Name) and tgt.id in self.points and not split_seq(tgt.id):
                    # a point's letter is roman even if written plainly ("A", "F'", "P_1")
                    self.label_override[tgt.id] = point_tex(tex) if isinstance(tex, str) else tex
                    if "dir" in kw: self.label_dir[tgt.id] = kw["dir"]
                    return
                if isinstance(tgt, Call) and tgt.fn == "angle":
                    self._add_anglemark(self._pts_args(tgt.args), st.mods, tex); return
                v = ev(tgt)
                if isinstance(v, PointSeq) and len(v) == 2: v = G.Line(v[0], v[1], "segment")
                if isinstance(v, G.Line) and v.kind in ("line", "ray"):
                    a, b = self.line_extent(v)
                    if self.axes is not None and self.panel.dim == 2:
                        pl = self._clip_to_view([a, b]); a, b = pl[0], pl[-1]
                    seg = np.array([self.P(a + (b - a) * t) for t in np.linspace(0, 1, 60)])
                    if seg[-1][1] < seg[0][1]: seg = seg[::-1]
                    dd = {"pls": [seg], "line": True, **kw}
                    if self.axes is not None and self.panel.dim == 2 and abs(v.d[0]) < 1e-9 * (1 + abs(v.d[1])):
                        dd["foot"] = np.array(self.P(V(float(v.p[0]), 0.0)))      # KICE: "x=k" under the x-axis
                    self.labels.append(Label(tex, "curve", dd)); return
                if isinstance(v, G.Line):
                    if (self.axes is not None and self.panel.dim == 2 and abs(v.d[0]) < 1e-9 * (1 + abs(v.d[1]))
                            and min(abs(v.p[1]), abs(v.q[1])) < 1e-9 * (1 + abs(v.d[1])) and not isinstance(kw.get("dir"), str)):
                        # a vertical segment standing on the x-axis ("x = k" drawn as a segment): label at its foot
                        seg = np.array([self.P(v.p + (v.q - v.p) * t) for t in np.linspace(0, 1, 30)])
                        self.labels.append(Label(tex, "curve", {"pls": [seg], "line": True, "foot": np.array(self.P(V(float(v.p[0]), 0.0)))})); return
                    self.labels.append(Label(tex, "segment", {"a": self.P(v.p), "b": self.P(v.q), **kw})); return
                if isinstance(v, (G.Graph, G.Implicit, G.PCurve, G.Circle, G.Arc)):
                    view = self.view_box()
                    if isinstance(v, (G.Circle, G.Arc)):
                        pls = [np.array([self.P(p) for p in (v.sample(120) if isinstance(v, G.Arc) else [v.at(t) for t in np.linspace(0, 2 * math.pi, 241)])])]
                    else:
                        pls = [np.array([self.P(p) for p in pl]) for pl in G.polyline_curve(v, view, 400)]
                    if "leader" in st.mods:   # KICE: label set off from the curve with a small curved arrow to it
                        self.math_items.append(("leader", pls, kw.get("dir", "bottomright"), tex)); return
                    self.labels.append(Label(tex, "curve", {"pls": pls, **kw})); return
                if isinstance(v, (G.Region, G.Polygon)):
                    pts = [p for piece in v.pieces for p in piece] if isinstance(v, G.Region) else v.pts
                    self.labels.append(Label(tex, "region", {"poly": np.array([self.P(p) for p in pts])})); return
                if _ispt(v):
                    self.labels.append(Label(tex, "free", {"p": self.P(v), **kw})); return
                raise KFigError(st.line, "label(target, \"tex\"): target must be a point, segment, curve, circle, region or angle(B, A, C)")
            if c.fn == "text":
                p = ev(c.args[0]); tex = ev(c.args[1])
                self.labels.append(Label(tex, "fixed", {"p": self.P(p)})); return
            if c.fn == "ticks":
                n = int(c.kw["n"].v) if "n" in c.kw else 1
                for a in c.args:
                    v = ev(a)
                    if isinstance(v, PointSeq): v = G.Line(v[0], v[1], "segment")
                    self.math_items.append(("ticks", (self.P(v.p), self.P(v.q)), n))
                return
            if c.fn == "dimension":
                # KICE length mark: a thin dashed arc bulging away from the figure, the length written on it
                A_, B_ = ev(c.args[0]), ev(c.args[1]); tex = ev(c.args[2]) if len(c.args) > 2 else ""
                if not isinstance(tex, str): tex = fmt_num(float(tex))
                a, b = np.asarray(self.P(A_), float), np.asarray(self.P(B_), float)
                allp = [np.asarray(self.P(p), float) for p in self.env.values() if _ispt(p) and len(p) == len(A_)]
                cen = np.mean(allp, 0) if allp else (a + b) / 2
                t = b - a; L = norm(t); nrm = V(-t[1], t[0]) / (L + 1e-15)
                side = c.kw.get("side")
                tol = max(1e-5, 2e-4 * (self.ref3 if self.panel.dim == 3 else max(L, 1.0)))

                def _pair_match(p, q, u, v):
                    return (norm(p - u) + norm(q - v) < tol) or (norm(p - v) + norm(q - u) < tol)

                def _poly_edge_sgn():
                    for _st, v in getattr(self, "_draw_vals", []):
                        if isinstance(v, G.Polygon):
                            P_ = [np.asarray(self.P(q), float) for q in v.pts]
                            for i in range(len(P_)):
                                e0, e1 = P_[i], P_[(i + 1) % len(P_)]
                                if _pair_match(e0, e1, a, b):
                                    pc = np.mean(P_, 0)
                                    return 1.0 if np.dot((a + b) / 2 - pc, nrm) >= 0 else -1.0
                    return None

                def _arc_chord_sgn():
                    for _st, v in getattr(self, "_draw_vals", []):
                        if isinstance(v, G.Arc):
                            c0 = v.circ
                            o = np.asarray(self.P(c0.c), float)
                            ra, rb = norm(a - o), norm(b - o)
                            if abs(ra - rb) > tol or min(ra, rb) < tol:
                                continue
                            tm = c0.at((v.t0 + v.t1) / 2)
                            am = np.asarray(self.P(tm), float)
                            return -1.0 if np.dot(am - (a + b) / 2, nrm) > 0 else 1.0
                    return None

                def _is_edge():
                    return _poly_edge_sgn() is not None

                sgn = _poly_edge_sgn()
                if sgn is None:
                    sgn = _arc_chord_sgn()
                if sgn is None:
                    sgn = 1.0 if np.dot((a + b) / 2 - cen, nrm) >= 0 else -1.0
                if abs(t[1]) < 0.35 * abs(t[0]) and not isinstance(side, Name) and not _is_edge() and _arc_chord_sgn() is None:
                    sgn = 1.0 if nrm[1] >= 0 else -1.0       # KICE: a horizontal mark that is not a side bulges upward
                if isinstance(side, Name) and side.id in ("in", "inside"): sgn = -sgn
                if isinstance(side, Name) and side.id in ("up", "down", "left", "right"):
                    want = {"up": V(0, 1), "down": V(0, -1), "left": V(-1, 0), "right": V(1, 0)}[side.id]
                    sgn = 1.0 if np.dot(nrm, want) >= 0 else -1.0
                bulge = float(ev(c.kw["bulge"])) if "bulge" in c.kw else 0.16
                h = bulge * L
                curve = lambda s_: a + t * s_ + nrm * sgn * h * 4 * s_ * (1 - s_)
                gap = 0.0 if not tex else min(0.2, 0.06 + 0.018 * len(tex))
                for s0, s1 in ((0.0, 0.5 - gap), (0.5 + gap, 1.0)):
                    if s1 > s0: self.prims.append(Prim([curve(s_) for s_ in np.linspace(s0, s1, 40)], dash=STYLE["guide_dash"], width=STYLE["axis"]))
                if tex: self.labels.append(Label(tex, "fixed", {"p": curve(0.5)}))
                return
            if c.fn == "guide":
                P = ev(c.args[0]); which = "both"
                if len(c.args) > 1 and isinstance(c.args[1], Name): which = c.args[1].id
                if self.panel.dim == 3:
                    raise KFigError(st.line, "guide() is for 2D axes figures")
                if which in ("x", "both"): self.prims.append(Prim([P, V(P[0], 0)], dash=STYLE["guide_dash"], width=STYLE["axis"]))
                if which in ("y", "both"): self.prims.append(Prim([P, V(0, P[1])], dash=STYLE["guide_dash"], width=STYLE["axis"]))
                return
            if c.fn in ("xtick", "ytick"):
                v = float(ev(c.args[0])); tex = ev(c.args[1]) if len(c.args) > 1 else fmt_num(v)
                if not isinstance(tex, str): tex = fmt_num(float(tex))
                p = V(v, 0) if c.fn == "xtick" else V(0, v)
                self.labels.append(Label(tex, c.fn, {"p": p})); return
            if c.fn in ("show", "pose"):
                return
        except GeoFail as ex:
            raise KFigError(st.line, f"annotation failed: {ex}")
        except KFigError as ex:
            ex.line = ex.line or st.line; raise
        raise KFigError(st.line, f"unknown annotation {c.fn}()")

def interleave(balls):
    w = [b for b in balls if not b[1]]; k = [b for b in balls if b[1]]
    out = []
    while w or k:
        if w: out.append(w.pop(0))
        if k: out.append(k.pop(0))
    return out

def catmull(ctrl, n):
    P = [np.array(p, float) for p in ctrl]
    out = []
    for i in range(len(P) - 1):
        p0 = P[max(i - 1, 0)]; p1 = P[i]; p2 = P[i + 1]; p3 = P[min(i + 2, len(P) - 1)]
        for t in np.linspace(0, 1, n, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-1])
    return out
