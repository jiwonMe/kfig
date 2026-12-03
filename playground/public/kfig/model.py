"""Meaning of a KFig program: evaluation, facts -> residuals, solving."""
from __future__ import annotations
import math, re, hashlib, difflib
import numpy as np
from scipy.optimize import least_squares
from .lang import (Num, Str, Name, Call, BinOp, Neg, Tuple_, List_, Abs, Cmp, Stmt, parse_program,
                   BUILTIN_FACTS, ANNOTS)
from .errors import KFigError
from . import geom as G
from . import runtime
from .geom import GeoFail, V, norm, unit

POINT_RE = re.compile(r"^[A-Z](?:[0-9]+|_[A-Za-z0-9]+)?'*$")
SEQ_TOK = re.compile(r"[A-Z](?:[0-9]+|_[a-z0-9]+)?'*")
CONSTS = {"pi": math.pi, "e": math.e, "deg": math.pi / 180, "inf": float("inf"), "True": True, "true": True, "false": False, "False": False, "else": True}
SIGNS = {"white", "gray", "black", "left", "right", "top", "bottom", "up", "down", "in", "inside", "out", "topleft", "topright", "bottomleft", "bottomright", "above", "below", "first", "second", "x", "y", "both", "upper", "lower", "semicircle", "triangle", "righttriangle", "orth"}

def is_point_name(s): return bool(POINT_RE.match(s))
def split_seq(s):
    if not s or not s[0].isupper(): return None
    toks = SEQ_TOK.findall(s)
    return toks if len(toks) >= 2 and "".join(toks) == s else None

class PointSeq(list):
    pass

# ------------------------------------------------------------------ evaluation
class Evaluator:
    def __init__(self, panel):
        self.panel = panel
        self.warn = None            # set of warnings collected on final evaluation

    def view(self, env):
        return self.panel.view_for(env)

    def ev(self, n, env):
        t = type(n)
        if t is Num: return n.v
        if t is Str: return n.v
        if t is Name:
            if n.id in env: return env[n.id]
            if n.id in CONSTS: return CONSTS[n.id]
            seq = split_seq(n.id)
            if seq and all(s in env for s in seq):
                return PointSeq([env[s] for s in seq])
            raise KFigError(None, f"unknown name {n.id!r}")
        if t is BinOp:
            a, b = self.ev(n.a, env), self.ev(n.b, env)
            if n.op in ("*", "/") and _ispt(a) and _ispt(b):
                raise KFigError(None, "cannot multiply two points; for a length write |AB| or dist(A, B)")
            if isinstance(a, PointSeq) or isinstance(b, PointSeq):
                raise KFigError(None, f"cannot do arithmetic on point list; write |AB| for a length")
            with np.errstate(all="ignore"):
                if n.op == "+": return a + b
                if n.op == "-": return a - b
                if n.op == "*": return a * b
                if n.op == "/": return a / b
                if n.op == "^": return np.power(a, b) if isinstance(a, np.ndarray) or isinstance(b, np.ndarray) else (a ** b if not (isinstance(a, float) and a < 0 and not float(b).is_integer()) else float("nan"))
        if t is Neg: return -self.ev(n.a, env)
        if t is Tuple_:
            items = [self.ev(i, env) for i in n.items]
            if all(isinstance(i, (int, float, np.floating)) for i in items): return np.array(items, dtype=float)
            return tuple(items)
        if t is List_: return [self.ev(i, env) for i in n.items]
        if t is Abs:
            a = n.a
            if type(a) is BinOp and a.op == "*" and type(a.a) is Name and type(a.b) is Name:
                pa, pb = self.ev(a.a, env), self.ev(a.b, env)
                if _ispt(pa) and _ispt(pb): return norm(pa - pb)      # |O_1 D| written with a space
            v = self.ev(n.a, env)
            if isinstance(v, PointSeq):
                if len(v) != 2: raise KFigError(None, "|..| of points needs exactly two points, e.g. |AB|")
                return norm(v[0] - v[1])
            if isinstance(v, G.Line): return norm(v.d)
            if isinstance(v, np.ndarray) and v.ndim == 1 and len(v) in (2, 3) and not self._scalar_ctx: return norm(v)
            return np.abs(v)
        if t is Cmp:
            a, b = self.ev(n.a, env), self.ev(n.b, env)
            return {"<": np.less, ">": np.greater, "<=": np.less_equal, ">=": np.greater_equal,
                    "==": np.isclose, "!=": np.not_equal}[n.op](a, b)
        if t is Call: return self.call(n, env)
        raise KFigError(None, f"cannot evaluate {n}")

    _scalar_ctx = False

    def call(self, n, env):
        fn = n.fn
        if fn in env and isinstance(env[fn], G.Fn):
            if len(n.args) != 1: raise KFigError(None, f"{fn}(x) takes one argument")
            return env[fn](self.ev(n.args[0], env))
        if fn in LAZY: return LAZY[fn](self, n, env)
        # implicit multiplication written like a call: `t (t + 1)`, `x(x - 2)`, `k (x - 1)` where the name is a number
        if fn in env and len(n.args) == 1 and not n.kw and isinstance(env[fn], (int, float, np.floating, np.ndarray)) \
                and not (isinstance(env[fn], np.ndarray) and env[fn].ndim == 1 and len(env[fn]) in (2, 3) and is_point_name(fn)):
            return env[fn] * self.ev(n.args[0], env)
        if fn in ("x", "y", "z") and len(n.args) == 1 and not n.kw:
            a = self.ev(n.args[0], env)
            if np.ndim(a) == 0:
                raise KFigError(None, f"{fn}(...) of a number: write {fn}*(...) for a product, or {fn}(P) for a point's coordinate")
        if fn not in BUILTINS:
            close = difflib.get_close_matches(fn, list(BUILTINS) + list(LAZY) + list(BUILTIN_FACTS) + list(ANNOTS), 3)
            raise KFigError(None, f"unknown function {fn}()", hint=("did you mean " + ", ".join(close) + "?") if close else "see the reference for the list of functions")
        args = [self.ev(a, env) for a in n.args]
        kw = {}
        for k, v in n.kw.items():
            if isinstance(v, Name) and v.id not in env and v.id in SIGNS: kw[k] = v.id
            else: kw[k] = self.ev(v, env)
        try:
            return BUILTINS[fn](self, env, *args, **kw)
        except TypeError as e:
            raise KFigError(None, f"bad arguments for {fn}(): {e}", hint=SIGS.get(fn))

# ------------------------------------------------------------------ builtins
def _pts(args):
    out = []
    for a in args:
        if isinstance(a, PointSeq): out.extend(a)
        else: out.append(a)
    return out

def _isnum(v): return isinstance(v, (int, float, np.floating)) and not isinstance(v, bool)
def _ispt(v): return isinstance(v, np.ndarray) and v.ndim == 1 and len(v) in (2, 3)

def b_segment(E, env, *a):
    p = _pts(a); return G.Line(p[0], p[1], "segment")
def b_line(E, env, *a):
    p = _pts(a)
    if len(p) == 1 and isinstance(p[0], G.Line): return G.Line(p[0].p, p[0].q, "line")
    return G.Line(p[0], p[1], "line")
def b_ray(E, env, *a):
    p = _pts(a); return G.Line(p[0], p[1], "ray")
def b_vector(E, env, *a):
    p = _pts(a); return G.Line(p[0], p[1], "vector")
def b_polygon(E, env, *a):
    return G.Polygon(_pts(a))
def b_mid(E, env, *a):
    p = _pts(a)
    if len(p) == 1 and isinstance(p[0], G.Line): return (p[0].p + p[0].q) / 2
    return (p[0] + p[1]) / 2
def b_divide(E, env, A, B, m, n):
    return (n * A + m * B) / (m + n)
def b_along(E, env, A, B, d):
    return A + d * unit(B - A)
def b_polar(E, env, C, r, t):
    return C + r * V(math.cos(t), math.sin(t))
def b_rotate(E, env, P, C, t):
    return G.rotate2(P, C, t)
def b_reflect(E, env, P, X):
    if _ispt(X): return 2 * X - P
    if isinstance(X, G.Line): return 2 * X.foot(P) - P
    raise GeoFail("reflect(P, point|line)")
def b_foot(E, env, P, X):
    if isinstance(X, G.Line): return X.foot(P)
    if isinstance(X, G.Plane):
        n = unit(X.n); return P - np.dot(P - X.p, n) * n
    raise GeoFail("foot(P, line|plane)")
def b_center(E, env, X):
    if isinstance(X, G.Circle): return X.c
    if isinstance(X, G.Arc): return X.circ.c
    raise GeoFail("center(circle)")
def b_circumcenter(E, env, *a):
    p = _pts(a); return G.circumcenter(*p)
def b_incenter(E, env, *a):
    p = _pts(a); return G.incenter(*p)
def b_centroid(E, env, *a):
    p = _pts(a); return sum(p) / len(p)
def b_circle(E, env, *a, normal=None):
    if len(a) == 1 and isinstance(a[0], PointSeq): a = tuple(a[0])
    if len(a) == 2 and _ispt(a[0]) and _isnum(a[1]):
        return G.Circle(a[0], float(a[1]), None if normal is None else np.asarray(normal, float))
    if len(a) == 2 and _ispt(a[0]) and _ispt(a[1]):
        n = None if normal is None else np.asarray(normal, float)
        return G.Circle(a[0], norm(a[1] - a[0]), n)
    if len(a) == 3 and all(_ispt(x) for x in a):
        c = G.circumcenter(*a)
        n = np.cross(a[1] - a[0], a[2] - a[0]) if len(a[0]) == 3 else None
        return G.Circle(c, norm(a[0] - c), n)
    raise GeoFail("circle(O, r) | circle(O, A) | circle(A, B, C)")
def b_incircle(E, env, *a):
    p = _pts(a); c = G.incenter(*p)
    n = np.cross(p[1] - p[0], p[2] - p[0]) if len(p[0]) == 3 else None
    return G.Circle(c, G.inradius(*p), n)
def b_arc(E, env, O, A, B):
    if isinstance(O, G.Circle): c = O
    else: c = G.Circle(O, norm(A - O))
    t0 = c.angle_of(A); t1 = c.angle_of(B)
    while t1 <= t0 + 1e-12: t1 += 2 * math.pi
    return G.Arc(c, t0, t1)
def b_semicircle(E, env, *a):
    p = _pts(a); A, B = p[0], p[1]
    O = (A + B) / 2; c = G.Circle(O, norm(B - O))
    t0 = c.angle_of(B); return G.Arc(c, t0, t0 + math.pi)
def b_sector(E, env, O, A, B):
    arc = b_arc(E, env, O, A, B)
    r = G.Region([[O], arc.sample(96), [O]]); r.sector = True   # a sector is a figure: outlined, filled only with `fill`
    return r
def b_perpline(E, env, l, P):
    d = l.d
    if len(d) == 2: return G.Line(P, P + G.perp2(d), "line")
    raise GeoFail("perpline in 3D is ambiguous; use foot()")
def b_parline(E, env, l, P):
    return G.Line(P, P + l.d, "line")
def b_bisector(E, env, *a):
    p = _pts(a); B, A, C = p
    d = unit(B - A) + unit(C - A)
    return G.Line(A, A + d, "ray")
def b_tangentline(E, env, c, P):
    if isinstance(c, G.Circle):
        return G.Line(P, P + G.perp2(P - c.c), "line")
    F = G.implicit_of(c); e = 1e-6
    g = V((F(P + V(e, 0)) - F(P - V(e, 0))) / (2 * e), (F(P + V(0, e)) - F(P - V(0, e))) / (2 * e))
    return G.Line(P, P + G.perp2(g), "line")
def b_tangentpoint(E, env, P, c, which="left"):
    d = norm(P - c.c)
    if d <= c.r: raise GeoFail("point inside circle has no tangent")
    t = math.acos(c.r / d); base = math.atan2(*(P - c.c)[::-1])
    cands = [c.c + c.r * V(math.cos(base + s * t), math.sin(base + s * t)) for s in (1, -1)]
    return _select(E, cands, which=which)
def b_plane(E, env, *a):
    if len(a) == 1 and isinstance(a[0], G.Circle) and a[0].n is not None: return G.Plane(a[0].c, a[0].n)
    p = _pts(a); return G.Plane(p[0], np.cross(p[1] - p[0], p[2] - p[0]))
def b_meet(E, env, a, b, **sel):
    if {type(a), type(b)} == {G.Plane, G.Sphere}: return b_section(E, env, a, b)
    def fix(o):
        return o
    ca, cb = a, b
    if isinstance(a, G.Circle) and isinstance(b, G.Line): ca, cb = b, a
    if isinstance(a, G.Arc) and isinstance(b, G.Line): ca, cb = b, a
    if isinstance(ca, G.Line) and isinstance(cb, G.Line): cands = G.line_line(ca, cb)
    elif isinstance(ca, G.Line) and isinstance(cb, G.Circle) and len(ca.p) == 2: cands = G.line_circle(ca, cb)
    elif isinstance(ca, G.Line) and isinstance(cb, G.Arc): cands = G.line_circle(ca, cb.circ)
    elif isinstance(ca, G.Circle) and isinstance(cb, G.Circle) and len(ca.c) == 2: cands = G.circle_circle(ca, cb)
    elif isinstance(ca, G.Line) and isinstance(cb, G.Plane):
        den = np.dot(ca.d, cb.n)
        if abs(den) < 1e-12: raise GeoFail("line parallel to plane")
        cands = [ca.p + np.dot(cb.p - ca.p, cb.n) / den * ca.d]
    else:
        if isinstance(ca, G.Line) and not isinstance(cb, G.Line): ca, cb = cb, ca
        cands = G.generic_meet(ca, cb, E.view(env))
    # keep only points actually on bounded pieces (segment / ray / arc / graph domain)
    def keep(p, o):
        if isinstance(o, G.Line) and o.kind != "line":
            t = o.param(p); return t >= -1e-7 and (o.kind == "ray" or t <= 1 + 1e-7)
        if isinstance(o, G.Arc): return G.on_object_residual(p, o)[1] < 1e-7
        if isinstance(o, G.Graph):
            return (o.lo is None or p[0] >= o.lo - 1e-9) and (o.hi is None or p[0] <= o.hi + 1e-9)
        return True
    cands = [p for p in cands if keep(p, a) and keep(p, b)]
    if not cands: raise GeoFail("the two objects do not meet")
    return _select(E, cands, **sel)

def _select(E, cands, which=None, other=None, near=None, index=None):
    cands = sorted(cands, key=lambda p: (round(float(p[0]), 9), float(p[1])))
    if other is not None:
        c2 = [p for p in cands if norm(p - other) > 1e-6 * (1 + norm(other))]
        if not c2: raise GeoFail("no intersection other than the given point")
        cands = sorted(c2, key=lambda p: -norm(p - other))[:1] if len(c2) > 1 else c2
    if near is not None:
        return min(cands, key=lambda p: norm(p - near))
    if index is not None:
        i = int(index) - 1
        if i >= len(cands): raise GeoFail(f"index={int(index)} but only {len(cands)} intersections")
        return cands[i]
    if which is not None:
        key = {"left": lambda p: p[0], "right": lambda p: -p[0], "bottom": lambda p: p[1], "lower": lambda p: p[1],
               "top": lambda p: -p[1], "upper": lambda p: -p[1], "first": lambda p: 0, "second": lambda p: 0}[which]
        if which == "second": return cands[min(1, len(cands) - 1)]
        return min(cands, key=key)
    if len(cands) > 1 and E.warn is not None:
        E.warn.add("ambiguous-meet")
    return cands[0]

def b_regvert(E, env, A, B, k, n):
    # k-th vertex (0-based) of the regular n-gon with consecutive vertices A, B, counter-clockwise
    p = [A, B]
    ext = 2 * math.pi / n
    for i in range(2, int(k) + 1):
        d = p[-1] - p[-2]; p.append(p[-1] + G.rotate2(d, V(0, 0), ext))
    return p[int(k)]
def b_rectvert(E, env, A, B, h, which):
    d = G.perp2(unit(B - A)) * h
    return B + d if which == 2 else A + d

def _sig(u): return 1 / (1 + math.exp(-max(min(u, 60), -60)))
def b_onpar(E, env, X, u):
    """Point on an object, parametrised by one unbounded number u (incidence elimination)."""
    if isinstance(X, G.Circle): return X.at(u)
    if isinstance(X, G.Arc): return X.circ.at(X.t0 + (X.t1 - X.t0) * _sig(u))
    if isinstance(X, G.Line):
        if X.kind in ("segment", "vector"): return X.p + _sig(u) * X.d
        if X.kind == "ray": return X.p + math.log1p(math.exp(min(u, 60))) * X.d
        return X.p + u * X.d
    if isinstance(X, G.Graph):
        lo = X.lo if X.lo is not None else -1e3; hi = X.hi if X.hi is not None else 1e3
        if X.lo is not None and X.hi is not None: x = lo + (hi - lo) * _sig(u)
        else: x = u
        return V(x, float(X.f(x)))
    raise GeoFail("internal: _onpar on unsupported object")

def b_graph(E, env, f, lo=None, hi=None):
    if not isinstance(f, G.Fn): raise GeoFail("graph(f) needs a function defined as f(x) = ...")
    return G.Graph(f, lo, hi)
def b_axes(E, env, x=None, y=None, z=None, ratio=1.0, labels=True):
    return G.Misc("axes", {"x": x, "y": y, "z": z, "ratio": ratio})
def b_grid(E, env, nx, ny, step=1.0):
    return G.Misc("grid", {"nx": int(nx), "ny": int(ny), "step": step})
def b_node(E, env, g, i, j):
    return V(i * g.data["step"], j * g.data["step"])
def b_roundtable(E, env, n, seats="gray", r=2.0):
    return G.Misc("roundtable", {"n": int(n), "r": r, "seats": seats})
def _asset(name):
    def f(E, env, *args, caption=None, **kw):
        return G.Misc("asset", {"fn": name, "args": list(args), "kw": kw, "caption": caption})
    return f
ASSET_NAMES = ("bag", "balls", "cards", "dice", "coins", "chairs", "boxes", "flipcard")
def b_solid(E, env, *a):
    return G.Solid(_pts(a), "hull")
def b_xsec(E, env, f, a, b, shape="square", at=None, height=None, lines=True):
    fn = f if isinstance(f, G.Fn) else None
    if fn is None: raise GeoFail("crosssection(f, a, b, shape=...): f must be a defined function name")
    sh = shape.id if hasattr(shape, "id") else str(shape)
    return G.Misc("xsec", {"f": fn, "a": float(a), "b": float(b), "shape": sh, "at": [float(v) for v in (at or [])], "height": height, "lines": bool(lines)})
def b_sphere(E, env, O, r):
    return G.Sphere(O, float(norm(r - O)) if _ispt(r) else float(r))
def b_section(E, env, a, b):
    """circle where a plane cuts a sphere (either order)"""
    pl, sp = (a, b) if isinstance(a, G.Plane) else (b, a)
    if not (isinstance(pl, G.Plane) and isinstance(sp, G.Sphere)): raise GeoFail("section(plane, sphere)")
    n = unit(pl.n); d = float(np.dot(sp.c - pl.p, n)); c = sp.c - d * n
    if abs(d) >= sp.r: raise GeoFail("the plane does not cut the sphere")
    return G.Circle(c, math.sqrt(sp.r ** 2 - d * d), n)
def b_cube(E, env, *a, side=2.0, size=None):
    return G.Solid(_pts(a), "hull")
def b_cylinder(E, env, O1, O2, r):
    axis = O2 - O1
    return G.Solid([], "cylinder", {"c1": G.Circle(O1, r, axis), "c2": G.Circle(O2, r, axis)})
def b_bottom(E, env, s): return s.extra["c1"]
def b_top(E, env, s): return s.extra["c2"]
def b_region(E, env, *pieces):
    out = []
    for p in pieces:
        if _ispt(p): out.append([p])
        elif isinstance(p, G.Arc): out.append(p.sample(96))
        elif isinstance(p, list): out.append(p)
        elif isinstance(p, G.Polygon): out.append(p.pts)
        elif isinstance(p, G.PCurve): out.append([p.pts_fn(t) for t in np.linspace(p.lo, p.hi, 120)])
        elif isinstance(p, G.Line): out.append([p.p, p.q])
        else: raise GeoFail("region(...) pieces must be points, arcs or along(curve, P, Q)")
    return G.Region(out)
def b_along_curve(E, env, obj, P, Q):
    if isinstance(obj, G.Graph):
        xs = np.linspace(P[0], Q[0], 160)
        return [V(x, float(obj.f(x))) for x in xs]
    if isinstance(obj, G.Circle):
        return b_arc(E, env, obj, P, Q).sample(96)
    if isinstance(obj, G.Arc):   # the part of the arc between P and Q, in either direction (never the complement)
        c = obj.circ
        def par(X):
            t = c.angle_of(np.asarray(X, float))
            while t < obj.t0 - 1e-9: t += 2 * math.pi
            while t > obj.t0 + 2 * math.pi: t -= 2 * math.pi
            return min(t, obj.t1) if t <= obj.t1 + (2 * math.pi - (obj.t1 - obj.t0)) / 2 else obj.t0
        tp, tq = par(P), par(Q)
        return [c.at(t) for t in np.linspace(tp, tq, 96)]
    if isinstance(obj, G.Line):
        return [P, Q]
    best = None
    for pl in G.polyline_curve(obj, E.view(env), 600):
        i = int(np.argmin([norm(p - P) for p in pl])); j = int(np.argmin([norm(p - Q) for p in pl]))
        err = norm(pl[i] - P) + norm(pl[j] - Q)
        if best is None or err < best[0]: best = (err, pl, i, j)
    _, pl, i, j = best
    seg = list(pl[i:j + 1]) if i <= j else list(pl[j:i + 1])[::-1]
    return [P] + seg + [Q]
def b_between(E, env, f, g, a, b):
    xs = np.linspace(a, b, 160)
    def val(h, x): return float(h(x)) if isinstance(h, G.Fn) else float(h)
    top = [V(x, val(f, x)) for x in xs]; bot = [V(x, val(g, x)) for x in xs[::-1]]
    return G.Region([top, bot])

def b_math1(fn):
    return lambda E, env, x: fn(x)
def b_log(E, env, a, b=None):
    with np.errstate(all="ignore"):
        if b is None: return np.log10(a)
        return np.log(b) / np.log(a)
def b_piecewise(E, env, *cases):
    conds = [c for c, _ in cases]; vals = [v for _, v in cases]
    shape = None
    for c in conds + vals:
        if isinstance(c, np.ndarray): shape = c.shape
    if shape is None:
        for c, v in cases:
            if c is True or (not isinstance(c, str) and bool(c)): return v
        return float("nan")
    cl = [np.broadcast_to(np.asarray(True if c is True else c), shape) for c in conds]
    vl = [np.broadcast_to(np.asarray(v, float), shape) for v in vals]
    return np.select(cl, vl, default=np.nan)
def b_case(E, env, c, v): return (c, v)
def b_and(E, env, a, b): return np.logical_and(a, b)

# measures (numbers)
def m_angle(E, env, *a):
    p = _pts(a)
    if len(p) == 2 and all(isinstance(x, G.Line) for x in p):
        d1, d2 = unit(p[0].d), unit(p[1].d); return math.acos(np.clip(abs(np.dot(d1, d2)), -1, 1))
    if len(p) != 3: raise KFigError(None, "angle needs three points: angle(B, A, C) is the angle at A")
    return G.angle_at(p[0], p[1], p[2])
def m_x(E, env, P): return float(P[0])
def m_y(E, env, P): return float(P[1])
def m_z(E, env, P): return float(P[2])
def m_dist(E, env, P, X):
    if _ispt(X): return norm(P - X)
    if isinstance(X, G.Line): return abs(X.dist(P))
    if isinstance(X, G.Plane): return abs(float(np.dot(P - X.p, unit(X.n))))
    if isinstance(X, G.Circle): return abs(norm(P - X.c) - X.r)
    if isinstance(X, G.Sphere): return abs(norm(P - X.c) - X.r)
    raise GeoFail("dist(P, point|line|plane|circle|sphere)")
def m_length(E, env, *a):
    p = _pts(a)
    if len(p) == 1 and isinstance(p[0], G.Line): return norm(p[0].d)
    return norm(p[0] - p[1])
def m_radius(E, env, c): return c.r if isinstance(c, (G.Circle, G.Sphere)) else c.circ.r
def m_area(E, env, *a):
    p = _pts(a)
    if len(p) == 1 and isinstance(p[0], G.Polygon): p = p[0].pts
    if len(p) == 1 and isinstance(p[0], G.Region): p = [q for piece in p[0].pieces for q in piece]
    if len(p) == 1 and isinstance(p[0], G.Circle): return math.pi * p[0].r ** 2
    if len(np.asarray(p[0])) == 3:   # planar polygon in space: |sum of cross products| / 2
        P = [np.asarray(q, float) for q in p]
        s3 = sum(np.cross(P[i] - P[0], P[i + 1] - P[0]) for i in range(1, len(P) - 1))
        return float(norm(s3)) / 2
    s = 0.0
    for i in range(len(p)):
        s += G.cross2(p[i], p[(i + 1) % len(p)])
    return abs(s) / 2
def m_slope(E, env, l):
    if isinstance(l, PointSeq): d = l[1] - l[0]
    else: d = l.d
    return float(d[1] / d[0]) if abs(d[0]) > 1e-12 else float("inf")

BUILTINS = {
    **{n: _asset(n) for n in ASSET_NAMES},
    "segment": b_segment, "line": b_line, "ray": b_ray, "vector": b_vector, "polygon": b_polygon,
    "mid": b_mid, "divide": b_divide, "along": b_along, "polar": b_polar, "rotate": b_rotate,
    "reflect": b_reflect, "foot": b_foot, "center": b_center, "circumcenter": b_circumcenter,
    "incenter": b_incenter, "centroid": b_centroid, "circle": b_circle, "incircle": b_incircle,
    "arc": b_arc, "semicircle": b_semicircle, "sector": b_sector, "perpline": b_perpline,
    "parline": b_parline, "bisector": b_bisector, "tangentline": b_tangentline,
    "tangentpoint": b_tangentpoint, "plane": b_plane, "meet": b_meet, "_regvert": b_regvert,
    "_rectvert": b_rectvert, "_onpar": b_onpar, "graph": b_graph, "axes": b_axes, "grid": b_grid, "node": b_node,
    "roundtable": b_roundtable, "solid": b_solid, "cube": b_cube, "cuboid": b_cube, "sphere": b_sphere, "crosssection": b_xsec, "section": b_section,
    "cylinder": b_cylinder, "bottom": b_bottom, "top": b_top, "region": b_region,
    "between": b_between, "piece": b_along_curve,
    "regular": lambda E, env, *a: G.Polygon(_pts(a)), "square": lambda E, env, *a: G.Polygon(_pts(a)),
    "rectangle": lambda E, env, *a: G.Polygon(_pts(a)),
    "sqrt": b_math1(np.sqrt), "sin": b_math1(np.sin), "cos": b_math1(np.cos), "tan": b_math1(np.tan),
    "sec": b_math1(lambda x: 1 / np.cos(x)), "exp": b_math1(np.exp), "ln": b_math1(np.log),
    "abs": b_math1(np.abs), "asin": b_math1(np.arcsin), "acos": b_math1(np.arccos), "atan": b_math1(np.arctan),
    "log": b_log, "min": lambda E, env, *a: min(a), "max": lambda E, env, *a: max(a),
    "piecewise": b_piecewise, "case": b_case, "and": b_and,
    "angle": m_angle, "x": m_x, "y": m_y, "z": m_z, "dist": m_dist, "length": m_length,
    "radius": m_radius, "area": m_area, "slope": m_slope,
}
SIGS = {
    "meet": "meet(obj1, obj2[, which=left|right|top|bottom | other=P | near=P | index=k])",
    "circle": "circle(O, r) | circle(O, A) | circle(A, B, C)",
    "divide": "divide(A, B, m, n)  # point P on AB with AP:PB = m:n",
    "arc": "arc(O, A, B)  # counter-clockwise arc of the circle centred O from A to B",
    "graph": "graph(f[, a, b])", "between": "between(f, g, a, b)  # region between two graphs (g may be a number)",
    "angle": "angle(B, A, C)  # angle at A", "along": "along(A, B, d)  # point at distance d from A toward B",
}

def l_curve(E, n, env):
    if len(n.args) != 1 or not isinstance(n.args[0], Cmp):
        raise KFigError(None, "curve(...) needs an equation in x and y, e.g. curve(x^2/9 + y^2/4 = 1)")
    c = n.args[0]
    def F(X, Y):
        e2 = dict(env); e2["x"] = X; e2["y"] = Y
        return E.ev(c.a, e2) - E.ev(c.b, e2)
    return G.Implicit(F)
def l_pcurve(E, n, env):
    var = n.args[0].id; body = n.args[1]
    lo, hi = E.ev(n.args[2], env), E.ev(n.args[3], env)
    def P(t):
        e2 = dict(env); e2[var] = t
        v = E.ev(body, e2); return np.asarray(v, float)
    return G.PCurve(P, lo, hi)
def l_graph(E, n, env):
    a0 = n.args[0]
    if isinstance(a0, Name) and isinstance(env.get(a0.id), G.Fn): f = env[a0.id]
    else: f = G.Fn("x", a0, env, "anon", E.ev)
    rest = [E.ev(a, env) for a in n.args[1:]]
    return G.Graph(f, *rest)
def l_angle_draw(E, n, env):
    return BUILTINS["angle"](E, env, *[E.ev(a, env) for a in n.args])
LAZY = {"curve": l_curve, "pcurve": l_pcurve, "graph": l_graph}

# ------------------------------------------------------------------ facts
K = 4
BIG = 1e3
def _pad(r):
    r = [float(x) for x in r][:K]
    return r + [0.0] * (K - len(r))

def hinge(v): return max(0.0, v)
def _touch_line_curve(panel, l, c, env):
    """Tangency of a line and a graph/implicit curve: g(t) = F(P + t d) must have a double root, i.e. the
    local extremum of g closest to 0 has value 0."""
    F = G.implicit_of(c)
    (x0, x1), (y0, y1) = panel.view_for(env)
    span = max(x1 - x0, y1 - y0) * 1.5
    d = unit(l.d); P0 = l.p
    n_ts = 81 if runtime.PYODIDE else 401
    ts = np.linspace(-span, span, n_ts)
    with np.errstate(all="ignore"):
        g = np.array([float(F(P0 + t * d)) for t in ts])
    ok = np.isfinite(g)
    if ok.sum() < 5: raise GeoFail("line misses the curve's domain")
    best = None
    for i in range(1, len(ts) - 1):
        if not (ok[i - 1] and ok[i] and ok[i + 1]): continue
        if (g[i] - g[i - 1]) * (g[i + 1] - g[i]) <= 0:   # local extremum of g
            a, b = ts[i - 1], ts[i + 1]
            s = 1.0 if g[i] <= g[i - 1] else -1.0          # minimum: minimise g; maximum: minimise -g
            h = lambda t: s * float(F(P0 + t * d))
            polish_iters = 22 if runtime.PYODIDE else 30
            for _ in range(polish_iters):
                m1, m2 = a + (b - a) * 0.382, a + (b - a) * 0.618
                if h(m1) < h(m2): b = m2
                else: a = m1
            v = float(F(P0 + (a + b) / 2 * d))
            if best is None or abs(v) < abs(best): best = v
    if best is None:   # monotone along the line: no tangency possible here; push toward the closest approach
        best = float(np.min(np.abs(g[ok])))
    return best
def _segdist(P, A, B):
    d = B - A; t = min(1.0, max(0.0, float(np.dot(P - A, d) / (np.dot(d, d) + 1e-300))))
    return float(norm(P - (A + t * d)))

class Panel:
    hard_w = 10.0
    def __init__(self, mode, args, stmts, index):
        self.mode, self.args, self.stmts, self.index = mode, args, stmts, index
        self.dim = 3 if mode == "space" else 2
        self.E = Evaluator(self)
        self.warnings = []
        self.compile()

    # ---------------------------------------------------- compile
    def compile(self):
        self.defs, self.params, self.facts, self.draws, self.annots = {}, {}, [], [], []
        self.def_stmt = {}
        self.consts = {}
        self.axes = None
        auto = 0
        for st in self.stmts:
            if st.kind == "param":
                self.params[st.name] = st
            elif st.kind in ("assign", "fundef"):
                if st.name in self.defs or st.name in self.params:
                    raise KFigError(st.line, f"{st.name!r} is defined twice", hint="each name gets exactly one definition")
                if st.name in CONSTS or st.name in BUILTINS:
                    raise KFigError(st.line, f"{st.name!r} is a reserved name")
                self.defs[st.name] = st
                if st.kind == "assign" and st.expr is not None:
                    v = st.expr
                    if isinstance(v, Call) and v.fn in ("axes",): self.axes = st
                    self._shape_defs(st, v)
                    # top-level assignments of drawables are drawn
                    self.draws.append(st)
            elif st.kind == "fact":
                self.facts.append(st)
            elif st.kind == "annot":
                self.annots.append(st)
            elif st.kind == "draw":
                if isinstance(st.expr, Call):
                    if st.expr.fn == "axes": self.axes = st
                    self._shape_defs(st, st.expr)
                self.draws.append(st)
        self._eliminate_incidences()
        # names used anywhere
        self.free_points = []
        used = []
        for st in self.stmts:
            for nm in self._names(st.expr, set(), st):
                used.append((nm, st))
            for a in st.args.values():
                if hasattr(a, "__class__"):
                    for nm in self._names(a, set(), st): used.append((nm, st))
        seen = set()
        for nm, st in used:
            if nm in self.defs or nm in self.params or nm in CONSTS or nm in seen: continue
            if is_point_name(nm):
                self.free_points.append(nm); seen.add(nm)
            elif split_seq(nm):
                for s in split_seq(nm):
                    if s not in self.defs and s not in seen:
                        self.free_points.append(s); seen.add(s)
            elif nm in SIGNS and False:
                pass
            else:
                close = difflib.get_close_matches(nm, list(self.defs) + self.free_points + list(self.params), 3)
                raise KFigError(st.line, f"unknown name {nm!r}",
                                hint=("did you mean " + ", ".join(close) + "? " if close else "") +
                                "points are Capitalised (A, P1, O_1, B'); helpers must be defined before use with name = ...")
        self.order = self._toposort()

    def _deps_closure(self, names):
        seen, stack = set(), list(names)
        while stack:
            n = stack.pop()
            if n in seen: continue
            seen.add(n)
            sq = split_seq(n)
            if sq and n not in self.defs: stack += sq; continue
            if n in self.defs:
                st = self.defs[n]
                stack += self._names(st.expr, {st.args.get("var")} if st.kind == "fundef" else set(), st)
        return seen

    def _eliminate_incidences(self):
        """A free point with a hard on(P, X) becomes P = _onpar(X, u): one number instead of two coordinates."""
        if self.dim != 2: return
        for st in self.facts:
            e = st.expr
            if st.soft or not isinstance(e, Call) or e.fn != "on" or len(e.args) != 2: continue
            P, X = e.args
            if not isinstance(P, Name) or not is_point_name(P.id) or P.id in self.defs: continue
            if isinstance(X, Call) and X.fn in ("curve", "polygon", "plane"): continue
            if isinstance(X, Name):
                d = self.defs.get(X.id)
                if d is None or (isinstance(d.expr, Call) and d.expr.fn in ("curve", "polygon", "plane", "regular", "square", "rectangle")):
                    continue
            if P.id in self._deps_closure(self._names(X, set(), st)): continue
            u = f"_u_{P.id}"
            self.params[u] = Stmt("param", st.line, st.src, name=u, args={"raw": True})
            self.defs[P.id] = Stmt("assign", st.line, st.src, name=P.id, expr=Call("_onpar", [X, Name(u)]))
            st.eliminated = True

    def _shape_defs(self, st, c):
        """Shape constructors that *define* their later vertices: regular, square, rectangle, cube."""
        if not isinstance(c, Call): return
        names = [a.id for a in c.args if isinstance(a, Name)]
        if c.fn in ("regular", "square"):
            if len(names) < 3 or len(names) != len(c.args):
                raise KFigError(st.line, f"{c.fn}() takes vertex names in counter-clockwise order, e.g. {c.fn}(A, B, C, D)")
            if c.fn == "square" and len(names) != 4: raise KFigError(st.line, "square(A, B, C, D) takes 4 vertices")
            n = len(names)
            for k in range(2, n):
                self._add_def(names[k], Call("_regvert", [Name(names[0]), Name(names[1]), Num(k), Num(n)]), st)
        elif c.fn == "rectangle":
            if len(names) != 4: raise KFigError(st.line, "rectangle(A, B, C, D) takes 4 vertices (counter-clockwise)")
            h = c.kw.get("height")
            if h is None:
                pn = f"_h{st.line}"
                self.params[pn] = Stmt("param", st.line, st.src, name=pn, args={"lo": Num(0.0), "hi": Num(1e6)})
                h = Name(pn)
            self._add_def(names[2], Call("_rectvert", [Name(names[0]), Name(names[1]), h, Num(2)]), st)
            self._add_def(names[3], Call("_rectvert", [Name(names[0]), Name(names[1]), h, Num(3)]), st)
        elif c.fn in ("cube", "cuboid"):
            if len(names) != 8: raise KFigError(st.line, f"{c.fn}(A, B, C, D, E, F, G, H[, side=s | size=(a, b, c)]): top face ABCD, bottom face EFGH (E under A)")
            if "size" in c.kw:
                sz = c.kw["size"]
                if not isinstance(sz, (Tuple_, List_)) or len(sz.items) != 3:
                    raise KFigError(st.line, "size=(a, b, c): length AB, width AD, height AE")
                sx, sy, sz_ = sz.items
            else:
                sx = sy = sz_ = c.kw.get("side", Num(2.0))
            co = [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1), (0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)]
            for nm, (a, b, d) in zip(names, co):
                self._add_def(nm, Tuple_([BinOp("*", Num(a), sx), BinOp("*", Num(b), sy), BinOp("*", Num(d), sz_)]), st)

    def _add_def(self, nm, expr, st):
        if nm in self.defs:
            raise KFigError(st.line, f"{nm!r} is already defined; a shape constructor defines it here")
        self.defs[nm] = Stmt("assign", st.line, st.src, name=nm, expr=expr)

    def _names(self, n, bound, st):
        out = []
        if n is None: return out
        t = type(n)
        if t is Name:
            if n.id not in bound and n.id not in CONSTS: out.append(n.id)
        elif t is Call:
            if st.kind == "fundef":
                bound = bound | {st.args["var"]}
            if n.fn == "curve": bound = bound | {"x", "y"}
            if n.fn == "pcurve" and n.args and isinstance(n.args[0], Name):
                bound = bound | {n.args[0].id}
                for a in n.args[1:]: out += self._names(a, bound, st)
                return out
            if n.fn == "guide":
                for a in n.args[1:]:
                    if isinstance(a, Name) and a.id in ("x", "y", "both"): continue
                    out += self._names(a, bound, st)
                out += self._names(n.args[0], bound, st) if n.args else []
                return out
            if n.fn == "graph" and n.args and not isinstance(n.args[0], Name):
                bound = bound | {"x"}
            for a in n.args: out += self._names(a, bound, st)
            for k, v in n.kw.items():
                if isinstance(v, Name) and v.id in SIGNS: continue
                out += self._names(v, bound, st)
        elif t in (BinOp, Cmp):
            out += self._names(n.a, bound, st) + self._names(n.b, bound, st)
        elif t in (Neg, Abs):
            out += self._names(n.a, bound, st)
        elif t in (Tuple_, List_):
            for a in n.items: out += self._names(a, bound, st)
        if st.kind == "fundef" and n is st.expr:
            out = [o for o in out if o != st.args["var"] and o not in ("x",)]
        return out

    def _toposort(self):
        deps = {}
        for nm, st in self.defs.items():
            ns = set(self._names(st.expr, {st.args.get("var")} if st.kind == "fundef" else set(), st))
            expanded = set()
            for d in ns:
                sq = split_seq(d)
                if sq and d not in self.defs: expanded |= set(sq)
                else: expanded.add(d)
            deps[nm] = {d for d in expanded if d in self.defs and d != nm}
        order, state = [], {}
        def visit(n, stack):
            if state.get(n) == 2: return
            if state.get(n) == 1:
                raise KFigError(self.defs[n].line, f"circular definition: {' -> '.join(stack + [n])}")
            state[n] = 1
            for d in sorted(deps[n]): visit(d, stack + [n])
            state[n] = 2; order.append(n)
        for n in self.defs: visit(n, [])
        return order

    # ---------------------------------------------------- variables
    def nvars(self):
        return self.dim * len(self.free_points) + len(self.params)

    def env_from(self, x, final=False):
        env = {}
        i = 0
        for p in self.free_points:
            env[p] = np.array(x[i:i + self.dim], dtype=float); i += self.dim
        for nm, st in self.params.items():
            u = x[i]; i += 1
            if st.args.get("raw"):
                env[nm] = float(u); continue
            lo = self.E.ev(st.args["lo"], env); hi = self.E.ev(st.args["hi"], env)
            env[nm] = lo + (hi - lo) / (1 + math.exp(-u)) if hi < 1e5 else lo + math.log1p(math.exp(min(u, 60)))
        for nm in self.order:
            st = self.defs[nm]
            if st.kind == "fundef":
                env[nm] = G.Fn(st.args["var"], st.expr, env, nm, self.E.ev)
                continue
            try:
                env[nm] = self.E.ev(st.expr, env)
            except KFigError as e:
                e.line = e.line or st.line; raise
        return env

    def view_for(self, env):
        if self.axes is not None:
            a = self.axes_data(env)
            if a and a["x"] is not None and a["y"] is not None:
                return (tuple(a["x"]), tuple(a["y"]))
        pts = [v for v in env.values() if _ispt(v) and len(v) == 2]
        if not pts: return ((-12, 12), (-12, 12))
        P = np.array(pts); lo, hi = P.min(0), P.max(0); s = max(max(hi - lo) * 1.5, 10.0)
        return ((lo[0] - s, hi[0] + s), (lo[1] - s, hi[1] + s))

    def axes_data(self, env):
        st = self.axes
        if st.kind == "assign" and st.name in env: return env[st.name].data
        if not hasattr(self, "_axes_cache"):
            self._axes_cache = self.E.ev(st.expr, {}).data
        return self._axes_cache

    # ---------------------------------------------------- residuals
    def fact_res(self, st, env):
        e = st.expr
        E = self.E
        if isinstance(e, Cmp):
            E._scalar_ctx = False
            a = E.ev(e.a, env); b = E.ev(e.b, env)
            if _ispt(a) and _ispt(b) and e.op == "==":
                return _pad(a - b)
            if not (_isnum(a) and _isnum(b)):
                raise KFigError(st.line, "a fact compares two numbers (lengths, angles, coordinates) or two points",
                                hint="e.g. |AB| = 3, angle(B, A, C) = 60deg, x(P) = 2, |AB| = |CD|")
            d = float(a - b)
            if self._is_len(e.a) and self._is_len(e.b) and e.op == "==":
                # homogeneous length relation (ratios, equal lengths): relative error, so collapsing
                # the figure (all lengths -> 0) never "satisfies" it
                return _pad([d / (abs(a) + abs(b) + 1e-9 * self._ref(env)) * 2 * self._ref(env) / 3])
            if e.op == "==": return _pad([d])
            # strict inequalities hold *visibly* (KICE draws generic positions, not boundary cases)
            mg = 0.03 if self._has_angle(e) else 0.05 * self._ref(env)
            if e.op in ("<", "<="): return _pad([hinge(d + mg)])
            if e.op in (">", ">="): return _pad([hinge(-d + mg)])
            if e.op == "!=": return _pad([hinge(1e-2 - abs(d))])
        fn = e.fn
        args = [E.ev(a, env) for a in e.args]
        ref = self._ref(env)
        m = 0.06 * ref
        if fn == "on":
            P, O = args[0], args[1]
            if isinstance(O, G.Polygon):
                ds = [abs(G.Line(O.pts[i], O.pts[(i + 1) % len(O.pts)], "segment").dist(P)) for i in range(len(O.pts))]
                return _pad([min(ds)])
            return _pad(G.on_object_residual(P, O))
        if fn in ("perpendicular", "parallel"):
            a, b = [self._dir(x) for x in args[:2]]
            if isinstance(args[0], G.Plane) and isinstance(args[1], G.Plane):
                # two planes: perpendicular <=> normals perpendicular; parallel <=> normals parallel
                n1, n2 = unit(args[0].n), unit(args[1].n)
                if fn == "perpendicular": return _pad([np.dot(n1, n2) * ref])
                return _pad(np.cross(n1, n2) * ref)
            if isinstance(args[1], G.Plane) and fn == "perpendicular":
                n = unit(args[1].n); d = unit(self._dir(args[0]))
                return _pad(np.cross(d, n) * ref)
            a, b = unit(a), unit(b)
            if fn == "perpendicular": return _pad([np.dot(a, b) * ref])
            if len(a) == 2: return _pad([G.cross2(a, b) * ref])
            return _pad(np.cross(a, b) * ref)
        if fn in ("horizontal", "vertical"):
            p = _pts(args)
            if len(p) == 1 and isinstance(p[0], G.Line): p = [p[0].p, p[0].q]
            A, B = p[0], p[1]
            if self.dim == 3:
                if fn == "horizontal": return _pad([B[1] - A[1], B[2] - A[2], hinge(m - (B[0] - A[0]))])
                return _pad([B[0] - A[0], B[1] - A[1], hinge(m - (B[2] - A[2]))])
            if fn == "horizontal": return _pad([B[1] - A[1], hinge(m - (B[0] - A[0]))])
            return _pad([B[0] - A[0], hinge(m - (B[1] - A[1]))])
        if fn == "collinear":
            p = _pts(args)
            r = [G.cross2(unit(p[1] - p[0]), p[i] - p[0]) for i in range(2, len(p))] if self.dim == 2 else \
                list(np.cross(unit(p[1] - p[0]), p[2] - p[0]))
            return _pad(r)
        if fn == "between":
            P, A, B = _pts(args)
            l = G.Line(A, B, "segment"); t = l.param(P)
            return _pad([l.dist(P), hinge(0.02 - t) * ref, hinge(t - 0.98) * ref])
        if fn == "touches":
            l, c = args
            if isinstance(l, G.Circle) and isinstance(c, G.Circle):
                d = norm(l.c - c.c); return _pad([min(abs(d - l.r - c.r), abs(d - abs(l.r - c.r)))])
            if isinstance(l, G.Circle): l, c = c, l
            if isinstance(c, G.Circle): return _pad([abs(l.dist(c.c)) - c.r])
            if isinstance(l, (G.Graph, G.Implicit)): l, c = c, l
            if isinstance(c, (G.Graph, G.Implicit)) and isinstance(l, G.Line):
                return _pad([_touch_line_curve(self, l, c, env)])
            if isinstance(c, (G.Graph, G.Implicit)) and isinstance(l, G.Circle):
                view = self.view_for(env); best = None
                for pl in G.polyline_curve(c, view, 600):
                    d = np.sqrt(((np.asarray(pl) - l.c) ** 2).sum(1)); v = float(d.min())
                    best = v if best is None else min(best, v)
                if best is None: raise GeoFail("curve not visible")
                return _pad([(best - l.r)])
            raise KFigError(st.line, "touches(a, b): line, circle, graph or curve(...) — e.g. touches(line(P, Q), curve(...))")
        if fn in ("above", "below"):
            P, l = args
            if isinstance(l, G.Line):
                y = l.dist(P) * (1 if l.d[0] >= 0 else -1)
            else:
                y = P[1] - (l[1] if _ispt(l) else float(l))
            return _pad([hinge(m - y)] if fn == "above" else [hinge(m + y)])
        if fn in ("leftof", "rightof"):
            P, Q = args
            dx = Q[0] - P[0]
            return _pad([hinge(m - dx)] if fn == "leftof" else [hinge(m + dx)])
        if fn in ("ccw", "cw"):
            p = _pts(args)
            if len(p) == 1 and isinstance(p[0], G.Polygon): p = p[0].pts
            s = sum(G.cross2(p[i][:2], p[(i + 1) % len(p)][:2]) for i in range(len(p))) / 2
            return _pad([hinge(0.05 * ref * ref - s) / ref] if fn == "ccw" else [hinge(0.05 * ref * ref + s) / ref])
        if fn in ("opposite", "sameside"):
            P, Q, l = args
            sp, sq = l.dist(P), l.dist(Q)
            if fn == "opposite": return _pad([hinge(m - sp * np.sign(sp or 1)) , hinge(sp * sq + m * m) / ref])
            return _pad([hinge(m * m - sp * sq) / ref])
        if fn in ("inside", "outside"):
            P, c = args
            if isinstance(c, G.Polygon):     # signed distance to the boundary (negative inside)
                q = [np.asarray(v, float)[:2] for v in c.pts]; P2 = np.asarray(P, float)[:2]
                dmin = min(G.Line(q[i], q[(i + 1) % len(q)], "segment").dist_seg(P2) if hasattr(G.Line, "dist_seg")
                           else _segdist(P2, q[i], q[(i + 1) % len(q)]) for i in range(len(q)))
                from matplotlib.path import Path as _MP
                d = -dmin if _MP(np.array(q)).contains_point(P2) else dmin
            else:
                d = norm(P - c.c) - c.r
            return _pad([hinge(d + m)] if fn == "inside" else [hinge(m - d)])
        if fn == "ground":
            p = _pts(args)
            return _pad([q[2] for q in p])
        if fn == "equal":
            vals = [norm(a.d) if isinstance(a, G.Line) else float(a) for a in args]
            return _pad([v - vals[0] for v in vals[1:]])
        if fn == "concyclic":
            p = _pts(args); c = G.circumcenter(p[0], p[1], p[2]); r = norm(p[0] - c)
            return _pad([norm(q - c) - r for q in p[3:]])
        if fn == "distinct":
            p = _pts(args)
            return _pad([hinge(m - norm(p[i] - p[j])) for i in range(len(p)) for j in range(i + 1, len(p))])
        raise KFigError(st.line, f"unknown fact {fn}()")

    def _has_angle(self, n):
        t = type(n)
        if t is Call: return n.fn == "angle" or any(self._has_angle(a) for a in n.args)
        if t in (BinOp, Cmp): return self._has_angle(n.a) or self._has_angle(n.b)
        if t in (Neg, Abs): return self._has_angle(n.a)
        return False

    def _is_len(self, n):
        """Syntactic: does this side of a comparison measure lengths (|AB|, dist, length, area)?"""
        t = type(n)
        if t is Abs: return True
        if t is Call: return n.fn in ("dist", "length", "radius", "area") or (n.fn not in BUILTINS and False)
        if t is BinOp:
            if n.op in ("*", "/"): return self._is_len(n.a) or self._is_len(n.b)
            return self._is_len(n.a) and self._is_len(n.b)
        if t is Neg: return self._is_len(n.a)
        return False

    def _dir(self, x):
        if isinstance(x, G.Line): return x.d
        if isinstance(x, PointSeq): return x[1] - x[0]
        if isinstance(x, G.Plane): return x.n
        raise GeoFail("expected a line, segment or two points")

    def _named_points(self, env):
        return [(k, v) for k, v in env.items() if _ispt(v) and k[0].isupper()]

    def _ref(self, env):
        pts = [v for k, v in self._named_points(env)]
        if len(pts) < 2: return 1.0
        P = np.array(pts); c = P.mean(0)
        return max(float(np.mean(np.sqrt(((P - c) ** 2).sum(1)))), 1e-3)

    def priors(self, env):
        """Soft conventions (weights << facts). They only choose among configurations the facts allow."""
        r = []
        pts = self._named_points(env)
        ref = self._ref(env)
        P = np.array([v for _, v in pts]) if pts else np.zeros((0, self.dim))
        has_axes = self.axes is not None
        if not has_axes and len(P):
            c = P.mean(0)
            r += list(0.01 * c)                                  # translation gauge
            r.append(0.08 * math.log(max(ref, 1e-12) / 3.0))      # scale gauge (log barrier: no collapse)
            if self.dim == 3 and self.base is None:
                pass
            if self.dim == 2 and self.base is not None:
                B, C = env[self.base[0]], env[self.base[1]]
                r.append(0.3 * (C[1] - B[1]) / ref)               # rotation gauge: base edge horizontal
                r.append(0.3 * hinge(0.2 * ref - (C[0] - B[0])) / ref)
        # polygons counter-clockwise, no sliver angles
        for poly in self.polys:
            try:
                q = [env[n] for n in poly]
            except KeyError:
                continue
            if self.dim == 2:
                s = sum(G.cross2(q[i], q[(i + 1) % len(q)]) for i in range(len(q))) / 2
                r.append(0.15 * hinge(0.05 * ref * ref - s) / ref)          # weak: counter-clockwise lettering
                sg = 1.0 if s >= 0 else -1.0
                for i in range(len(q)):                                     # convex: every turn the same way
                    turn = G.cross2(q[i] - q[i - 1], q[(i + 1) % len(q)] - q[i]) / (ref * ref)
                    r.append(1.0 * hinge(0.02 - sg * turn))
                    try: a = G.angle_at(q[i - 1], q[i], q[(i + 1) % len(q)])
                    except GeoFail: a = 0
                    r.append(0.3 * hinge(0.6 - a))
        # `param t in (lo, hi) ~ v`: stay near the depicted value
        for nm, st in self.params.items():
            if "approx" in st.args and nm in env:
                v = float(self.E.ev(st.args["approx"], env)); lo = float(self.E.ev(st.args["lo"], env)); hi = float(self.E.ev(st.args["hi"], env))
                sc = max(abs(v) * 0.15, (hi - lo) * 0.05 if hi < 1e5 else abs(v) * 0.15, 1e-6)
                r.append(0.6 * (float(env[nm]) - v) / sc)
        # separation of distinct named points
        n = len(P)
        for i in range(n):
            for j in range(i + 1, n):
                d = norm(P[i] - P[j])
                r.append(0.3 * hinge(0.45 * ref - d) / ref)
        return r

    def residuals(self, x):
        try:
            env = self.env_from(x)
        except GeoFail:
            return np.full(self.nres, BIG)
        out = []
        for st in self.facts:
            try:
                rr = self.fact_res(st, env)
            except GeoFail:
                rr = [BIG] * K
            w = 0.3 if st.soft else self.hard_w
            out += [w * v for v in rr]
        try:
            pr = self.priors(env)
        except GeoFail:
            pr = [BIG] * self.nprior
        pr = (pr + [0.0] * self.nprior)[:self.nprior]
        out += pr
        out = np.array(out, float)
        out[~np.isfinite(out)] = BIG
        return out

    # ---------------------------------------------------- solve
    def _pyodide_fast_solve(self) -> bool:
        if not runtime.PYODIDE:
            return False
        for st in self.facts:
            e = st.expr
            if isinstance(e, Call) and e.fn == "touches":
                return True
        return False

    def solve(self, starts=30, seed=0):
        fast = self._pyodide_fast_solve()
        if fast:
            starts = min(starts, 22)
        self.polys = []
        self.base = None
        for st in self.draws:
            e = st.expr
            if isinstance(e, Call) and e.fn in ("polygon", "regular", "square", "rectangle"):
                names = []
                for a in e.args:
                    if isinstance(a, Name):
                        names += split_seq(a.id) if split_seq(a.id) and a.id not in self.defs else [a.id]
                self.polys.append(names)
        has_pose = any(isinstance(st.expr, Call) and st.expr.fn in ("horizontal", "vertical", "ground")
                       for st in self.facts)
        if not has_pose and self.polys and len(self.polys[0]) >= 3:
            self.base = (self.polys[0][1], self.polys[0][2])
        elif not has_pose:
            for st in self.draws:
                e = st.expr
                if isinstance(e, Call) and e.fn == "segment" and len(e.args) == 2 and all(isinstance(a, Name) for a in e.args):
                    self.base = (e.args[0].id, e.args[1].id); break
        nv = self.nvars()
        h = int(hashlib.md5(("|".join(s.src for s in self.stmts) + str(seed)).encode()).hexdigest()[:8], 16)
        rng = np.random.default_rng(h)
        # residual sizes: probe with a random point until evaluation succeeds
        self.nprior = 0; self.nres = 0
        probe = None
        for _ in range(200):
            x0 = rng.normal(0, 2.5, nv)
            try:
                env = self.env_from(x0)
                self.nprior = len(self.priors(env)); probe = x0; break
            except GeoFail:
                continue
            except KFigError:
                raise
        if probe is None:
            if nv == 0:
                env = self.env_from(np.zeros(0))  # will raise a geometric failure with a message
            raise KFigError(None, "could not construct the figure for any starting configuration (a construction always fails)",
                            hint="check meet(...) of objects that never intersect, or arguments in the wrong order")
        self.nres = K * len(self.facts) + self.nprior
        # validate every fact once (errors in facts should surface as messages, not silently)
        env = self.env_from(probe)
        for st in self.facts:
            try: self.fact_res(st, env)
            except GeoFail: pass
            except KFigError as e:
                e.line = e.line or st.line; raise
        if nv == 0:
            self.x = np.zeros(0); self.cost = 0.0
            return self.finish()
        best = None; good = 0
        for k in range(starts):
            x0 = rng.normal(0, 2.5, nv) if k else probe
            if k % 3 == 2: x0 = rng.normal(0, 6.0, nv)
            r0 = self.residuals(x0)
            if np.max(np.abs(r0)) >= BIG and k:
                continue
            try:
                # homotopy: shape conventions first (facts weak), then facts dominate
                self.hard_w = 1.0
                cap_a = 13 if fast else 15
                cap_b = 26 if fast else 30
                s0 = least_squares(self.residuals, x0, method="trf", max_nfev=cap_a * (nv + 1), xtol=1e-6, ftol=1e-6, gtol=1e-6)
                self.hard_w = 10.0
                sol = least_squares(self.residuals, s0.x, method="trf", max_nfev=cap_b * (nv + 1), xtol=1e-9, ftol=1e-9, gtol=1e-9)
            except Exception:
                self.hard_w = 10.0
                continue
            hard = self._hard_cost(sol.x)
            pref = float(sum(np.sum((sol.fun[i * K:(i + 1) * K] / 0.3) ** 2) for i, st in enumerate(self.facts) if st.soft))
            soft = float(np.sum(sol.fun[K * len(self.facts):] ** 2))
            degen = self._degenerate(sol.x)
            # ranking: facts hold > no collapsed points > `prefer` facts > conventions
            key = (round(hard, 6) if hard > 1e-4 else 0.0, degen, round(pref, 6) if pref > 1e-6 else 0.0, round(soft, 5))
            if key[0] == 0.0 and degen == 0 and pref < 1e-6: good += 1
            if best is None or key < best[0]:
                best = (key, sol.x)
            if good >= 3 and k >= 5:
                break
        if best is None:
            raise KFigError(None, "solver failed: every start hit an impossible construction")
        # polish: facts exact, conventions only break ties
        self.hard_w = 1e4
        try:
            sol = least_squares(self.residuals, best[1], method="trf", max_nfev=40 * (nv + 1), xtol=1e-13, ftol=1e-13, gtol=1e-13)
            if self._hard_cost(sol.x) <= self._hard_cost(best[1]) + 1e-12: best = (best[0], sol.x)
        finally:
            self.hard_w = 10.0
        self.x = best[1]
        return self.finish()

    def _degenerate(self, x):
        """Number of distinct named points that collapsed onto each other (a degenerate solution)."""
        try: env = self.env_from(x)
        except GeoFail: return 99
        pts = [v for _, v in self._named_points(env)]
        ref = self._ref(env); n = 0
        for i in range(len(pts)):
            for j in range(i + 1, len(pts)):
                if norm(pts[i] - pts[j]) < 0.06 * ref: n += 1
        return n

    def _hard_cost(self, x):
        r = self.residuals(x)[:K * len(self.facts)] / self.hard_w
        hard = [r[i * K:(i + 1) * K] for i, st in enumerate(self.facts) if not st.soft]
        return float(sum(np.sum(np.square(h)) for h in hard))

    def finish(self):
        self.E.warn = set()
        env = self.env_from(self.x)
        # re-evaluate to collect warnings (ambiguous meets)
        self.env = env
        report = []
        ref = self._ref(env)
        for st in self.facts:
            if st.soft: continue
            try:
                r = np.array(self.fact_res(st, env))
            except GeoFail as e:
                report.append((st, float("inf"), str(e))); continue
            v = float(np.max(np.abs(r)))
            if v > 1e-4 * max(ref, 1):
                report.append((st, v, None))
        self.violations = report
        if "ambiguous-meet" in self.E.warn:
            self.warnings.append("a meet(...) has several intersection points and no selector; the leftmost was used. "
                                 "Add which=left|right|top|bottom, other=P or near=P.")
        self.E.warn = None
        self.dof = self.dof_report()
        return env

    def dof_report(self):
        nv = self.nvars()
        if nv == 0: return []
        nh = [i for i, st in enumerate(self.facts) if not st.soft]
        def hard(x):
            r = self.residuals(x)
            return np.concatenate([r[i * K:(i + 1) * K] for i in nh]) if nh else np.zeros(1)
        x = self.x; eps = 1e-6
        J = np.zeros((len(hard(x)), nv))
        h0 = hard(x)
        for j in range(nv):
            xp = x.copy(); xp[j] += eps
            J[:, j] = (hard(xp) - h0) / eps
        # gauge directions: variable changes that move every named point by a similarity motion
        gauge = []
        if self.axes is None:
            env0 = self.env_from(x)
            names = [k for k, _ in self._named_points(env0)]
            P0 = np.concatenate([env0[k] for k in names])
            JP = np.zeros((len(P0), nv))
            for j in range(nv):
                xp = x.copy(); xp[j] += eps
                try:
                    e1 = self.env_from(xp); JP[:, j] = (np.concatenate([e1[k] for k in names]) - P0) / eps
                except GeoFail:
                    pass
            pts = P0.reshape(-1, self.dim); cen = pts.mean(0)
            if self.dim == 2:
                motions = [lambda q: V(1, 0), lambda q: V(0, 1), lambda q: V(-q[1], q[0]), lambda q: q]
            else:
                motions = [lambda q: V(1, 0, 0), lambda q: V(0, 1, 0), lambda q: V(0, 0, 1),
                           lambda q: np.cross(V(1, 0, 0), q), lambda q: np.cross(V(0, 1, 0), q),
                           lambda q: np.cross(V(0, 0, 1), q), lambda q: q]
            for mo in motions:
                dp = np.concatenate([mo(q - cen) for q in pts]).astype(float)
                dx, *_ = np.linalg.lstsq(JP, dp, rcond=None)
                if norm(JP @ dx - dp) < 1e-3 * max(1.0, norm(dp)): gauge.append(dx)
        u, s, vt = np.linalg.svd(J, full_matrices=True)
        tol = 1e-5 * max(1.0, s.max() if len(s) else 1.0)
        rank = int(np.sum(s > tol))
        null = vt[rank:]
        if len(null) and gauge:
            # only gauge motions the facts really leave free (e.g. no scale gauge when a length is given)
            gin = [g / norm(g) for g in gauge if norm(g) > 0 and norm(J @ (g / norm(g))) < 1e-4 * max(1.0, s.max())]
            if gin:
                Q, _ = np.linalg.qr(np.array(gin).T)
                null = null - (null @ Q) @ Q.T
                _, ss, vv = np.linalg.svd(null, full_matrices=False)
                null = vv[ss > 1e-3]
        out = []
        for v in null:
            movers = []
            mags = [norm(v[self.dim * i:self.dim * i + self.dim]) for i in range(len(self.free_points))] + \
                   [abs(v[self.dim * len(self.free_points) + k]) for k in range(len(self.params))]
            top = max(mags) if mags else 0
            names = self.free_points + [("rectangle height" if p.startswith("_h") else p[3:] if p.startswith("_u_") else p) for p in self.params]
            movers = [nm for nm, w in zip(names, mags) if w > 0.5 * top]
            out.append(movers)
        return out

def build(text):
    stmts = parse_program(text)
    panels, cur, mode, args = [], [], "plane", {}
    for st in stmts:
        if st.kind == "figure":
            if cur or panels:
                if cur: panels.append((mode, args, cur))
            mode, args, cur = st.name, st.args, []
            continue
        cur.append(st)
    if cur or not panels: panels.append((mode, args, cur))
    out = []
    for i, (m, a, s) in enumerate(panels):
        p = Panel(m, a, s, i)
        out.append(p)
    return out
