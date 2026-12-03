"""Geometric value types and exact constructions (2D and 3D)."""
from __future__ import annotations
import math
import numpy as np
from dataclasses import dataclass, field

class GeoFail(Exception):
    """A construction has no solution for the current configuration (e.g. lines parallel)."""

def V(*a): return np.array(a, dtype=float)
def norm(v): return float(np.sqrt(np.dot(v, v)))
def unit(v):
    n = norm(v)
    if n < 1e-12: raise GeoFail("zero-length direction")
    return v / n
def perp2(v): return np.array([-v[1], v[0]])
def cross2(a, b): return float(a[0] * b[1] - a[1] * b[0])

@dataclass
class Line:
    p: np.ndarray
    q: np.ndarray
    kind: str = "line"          # segment | line | ray | vector
    @property
    def d(self): return self.q - self.p
    def dist(self, x):          # signed in 2D, unsigned in 3D
        if len(x) == 2: return cross2(unit(self.d), x - self.p)
        d = unit(self.d); w = x - self.p
        return norm(w - np.dot(w, d) * d)
    def foot(self, x):
        d = unit(self.d); return self.p + np.dot(x - self.p, d) * d
    def param(self, x):
        d = self.d; return float(np.dot(x - self.p, d) / np.dot(d, d))

@dataclass
class Circle:
    c: np.ndarray
    r: float
    n: np.ndarray | None = None  # plane normal in 3D
    def basis(self):
        if self.n is None: return V(1, 0), V(0, 1)
        n = unit(self.n)
        a = np.cross(n, V(0, 0, 1)) if abs(n[2]) < 0.9 else np.cross(n, V(0, 1, 0))
        # for horizontal circles use x-axis as the 0-angle direction
        if abs(n[2]) >= 0.9: a = V(1, 0, 0)
        a = unit(a - np.dot(a, n) * n); b = np.cross(n, a)
        return a, b
    def at(self, t):
        a, b = self.basis(); return self.c + self.r * (math.cos(t) * a + math.sin(t) * b)
    def angle_of(self, x):
        a, b = self.basis(); w = x - self.c
        return math.atan2(np.dot(w, b), np.dot(w, a))

@dataclass
class Arc:
    circ: Circle
    t0: float
    t1: float                   # ccw from t0 to t1 (t1 > t0)
    def sample(self, n=96):
        return [self.circ.at(t) for t in np.linspace(self.t0, self.t1, n)]

@dataclass
class Plane:
    p: np.ndarray
    n: np.ndarray

@dataclass
class Sphere:
    c: np.ndarray
    r: float

@dataclass
class Polygon:
    pts: list
    names: list = field(default_factory=list)

@dataclass
class Fn:
    var: str
    body: object
    env: dict
    name: str = "f"
    evaluator: object = None
    def __call__(self, x):
        env = dict(self.env); env[self.var] = x
        return self.evaluator(self.body, env)

@dataclass
class Graph:
    f: Fn
    lo: float | None = None
    hi: float | None = None
    lo_open: bool = False
    hi_open: bool = False

@dataclass
class Implicit:
    F: object                    # callable (x, y) -> value (vectorised)
    name: str = "curve"

@dataclass
class PCurve:
    pts_fn: object               # callable t -> point
    lo: float
    hi: float

@dataclass
class Region:
    pieces: list                 # list of polylines (lists of points) to concatenate

@dataclass
class Solid:
    verts: list
    kind: str = "hull"           # hull | cylinder
    extra: dict = field(default_factory=dict)

@dataclass
class Misc:
    kind: str
    data: dict

# ------------------------------------------------------------- constructions
def line_line(l1: Line, l2: Line):
    if len(l1.p) == 3:
        d1, d2 = l1.d, l2.d; w = l1.p - l2.p
        a, b, c = np.dot(d1, d1), np.dot(d1, d2), np.dot(d2, d2)
        dd, e = np.dot(d1, w), np.dot(d2, w)
        den = a * c - b * b
        if abs(den) < 1e-12: raise GeoFail("lines are parallel")
        s = (b * e - c * dd) / den
        return [l1.p + s * d1]
    den = cross2(l1.d, l2.d)
    if abs(den) < 1e-12 * max(1, norm(l1.d) * norm(l2.d)): raise GeoFail("lines are parallel")
    s = cross2(l2.p - l1.p, l2.d) / den
    return [l1.p + s * l1.d]

def line_circle(l: Line, c: Circle):
    d = unit(l.d); f = l.p - c.c
    b = np.dot(f, d); cc = np.dot(f, f) - c.r ** 2
    disc = b * b - cc
    if disc < -1e-9 * max(1, c.r ** 2): raise GeoFail("line misses circle")
    s = math.sqrt(max(disc, 0))
    return [l.p + (-b - s) * d, l.p + (-b + s) * d]

def circle_circle(a: Circle, b: Circle):
    d = norm(b.c - a.c)
    if d < 1e-12: raise GeoFail("concentric circles")
    x = (d * d + a.r ** 2 - b.r ** 2) / (2 * d)
    h2 = a.r ** 2 - x * x
    if h2 < -1e-9 * max(1, a.r ** 2): raise GeoFail("circles do not meet")
    h = math.sqrt(max(h2, 0)); u = (b.c - a.c) / d
    m = a.c + x * u
    return [m + h * perp2(u), m - h * perp2(u)]

def circumcenter(a, b, c):
    if len(a) == 3:
        ab, ac = b - a, c - a; n = np.cross(ab, ac)
        nn = np.dot(n, n)
        if nn < 1e-14: raise GeoFail("collinear points have no circumcircle")
        return a + (np.dot(ac, ac) * np.cross(n, ab) + np.dot(ab, ab) * np.cross(ac, n)) / (2 * nn)
    d = 2 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]))
    if abs(d) < 1e-12: raise GeoFail("collinear points have no circumcircle")
    ux = (np.dot(a, a) * (b[1] - c[1]) + np.dot(b, b) * (c[1] - a[1]) + np.dot(c, c) * (a[1] - b[1])) / d
    uy = (np.dot(a, a) * (c[0] - b[0]) + np.dot(b, b) * (a[0] - c[0]) + np.dot(c, c) * (b[0] - a[0])) / d
    return V(ux, uy)

def incenter(a, b, c):
    la, lb, lc = norm(b - c), norm(c - a), norm(a - b)
    s = la + lb + lc
    if s < 1e-12: raise GeoFail("degenerate triangle")
    return (la * a + lb * b + lc * c) / s

def inradius(a, b, c):
    la, lb, lc = norm(b - c), norm(c - a), norm(a - b)
    s = (la + lb + lc) / 2
    area = math.sqrt(max(s * (s - la) * (s - lb) * (s - lc), 0))
    return area / s

def angle_at(b, a, c):
    u, w = b - a, c - a
    nu, nw = norm(u), norm(w)
    if nu < 1e-12 or nw < 1e-12: raise GeoFail("angle with coincident points")
    cs = np.clip(np.dot(u, w) / (nu * nw), -1, 1)
    return math.acos(cs)

def rotate2(p, c, t):
    w = p - c; cs, sn = math.cos(t), math.sin(t)
    return c + V(cs * w[0] - sn * w[1], sn * w[0] + cs * w[1])

def polyline_curve(obj, view, n=400):
    """Sample any 1-D object as a list of polylines (each an (k,dim) array) inside `view`."""
    (x0, x1), (y0, y1) = view
    if isinstance(obj, Line):
        if obj.kind in ("segment", "vector"): return [np.array([obj.p, obj.q])]
        big = 4 * max(x1 - x0, y1 - y0) + norm(obj.p)
        d = unit(obj.d)
        a = obj.p if obj.kind == "ray" else obj.p - big * d
        return [np.array([a, obj.p + big * d])]
    if isinstance(obj, Circle):
        return [np.array([obj.at(t) for t in np.linspace(0, 2 * math.pi, n + 1)])]
    if isinstance(obj, Arc):
        return [np.array(obj.sample(n))]
    if isinstance(obj, Graph):
        lo = x0 if obj.lo is None else obj.lo
        hi = x1 if obj.hi is None else obj.hi
        xs = np.linspace(lo, hi, n * 2)
        with np.errstate(all="ignore"):
            ys = np.asarray(obj.f(xs), dtype=float) * np.ones_like(xs)
        # jump discontinuities (piecewise functions): break the polyline instead of drawing a riser
        dy = np.abs(np.diff(ys)); med = np.nanmedian(dy) if len(dy) else 0
        jumps = np.where((dy > 0.04 * (y1 - y0)) & (dy > 25 * (med + 1e-12)))[0]
        out = []
        start = 0
        for j in list(jumps) + [len(xs) - 1]:
            out += split_finite(xs[start:j + 1], ys[start:j + 1], y0, y1)
            start = j + 1
        return out
    if isinstance(obj, Implicit):
        import contourpy
        gx = np.linspace(x0, x1, 360); gy = np.linspace(y0, y1, 360)
        X, Y = np.meshgrid(gx, gy)
        with np.errstate(all="ignore"):
            Z = np.asarray(obj.F(X, Y), dtype=float) * np.ones_like(X)
        Z = np.where(np.isfinite(Z), Z, 1e9)
        gen = contourpy.contour_generator(gx, gy, Z)
        return [np.array(l) for l in gen.lines(0) if len(l) > 1]
    if isinstance(obj, PCurve):
        ts = np.linspace(obj.lo, obj.hi, n)
        return [np.array([obj.pts_fn(t) for t in ts])]
    if isinstance(obj, Polygon):
        return [np.array(obj.pts + [obj.pts[0]])]
    raise GeoFail(f"cannot sample {type(obj).__name__}")

def split_finite(xs, ys, y0, y1):
    """Split a graph into runs inside [y0-m, y1+m]; clip run ends exactly at the window edge."""
    m = 0.0
    lo, hi = y0 - m, y1 + m
    ok = np.isfinite(ys) & (ys >= lo) & (ys <= hi)
    runs, cur = [], []
    for i in range(len(xs)):
        if ok[i]:
            if not cur and i > 0 and np.isfinite(ys[i - 1]):
                yb = hi if ys[i - 1] > hi else lo
                t = (yb - ys[i - 1]) / (ys[i] - ys[i - 1]); cur.append([xs[i - 1] + t * (xs[i] - xs[i - 1]), yb])
            cur.append([xs[i], ys[i]])
        else:
            if cur:
                if np.isfinite(ys[i]):
                    yb = hi if ys[i] > hi else lo
                    t = (yb - ys[i - 1]) / (ys[i] - ys[i - 1]); cur.append([xs[i - 1] + t * (xs[i] - xs[i - 1]), yb])
                runs.append(np.array(cur)); cur = []
    if cur: runs.append(np.array(cur))
    return [r for r in runs if len(r) > 1]

def implicit_of(obj):
    """Scalar function whose zero set is the object (for generic intersections / on())."""
    if isinstance(obj, Line):
        return lambda p: obj.dist(p)
    if isinstance(obj, Circle):
        return lambda p: norm(p - obj.c) - obj.r
    if isinstance(obj, Arc):
        return lambda p: norm(p - obj.circ.c) - obj.circ.r
    if isinstance(obj, Graph):
        return lambda p: float(p[1] - obj.f(p[0]))
    if isinstance(obj, Implicit):
        def F(p, eps=1e-5):
            v = float(obj.F(p[0], p[1]))
            gx = (float(obj.F(p[0] + eps, p[1])) - float(obj.F(p[0] - eps, p[1]))) / (2 * eps)
            gy = (float(obj.F(p[0], p[1] + eps)) - float(obj.F(p[0], p[1] - eps))) / (2 * eps)
            g = math.hypot(gx, gy)
            return v / g if g > 1e-9 else v
        return F
    raise GeoFail(f"{type(obj).__name__} has no implicit form")

def implicit_vec(obj):
    """Vectorised implicit function on an (n,2) array, when cheap; else None."""
    if isinstance(obj, Line) and len(obj.p) == 2:
        d = unit(obj.d); return lambda P: d[0] * (P[:, 1] - obj.p[1]) - d[1] * (P[:, 0] - obj.p[0])
    if isinstance(obj, Circle) and obj.n is None:
        return lambda P: np.sqrt(((P - obj.c) ** 2).sum(1)) - obj.r
    if isinstance(obj, Arc):
        c = obj.circ; return lambda P: np.sqrt(((P - c.c) ** 2).sum(1)) - c.r
    if isinstance(obj, Graph):
        def F(P):
            with np.errstate(all="ignore"):
                return P[:, 1] - np.asarray(obj.f(P[:, 0]), float) * np.ones(len(P))
        return F
    return None

def generic_meet(a, b, view):
    Fb = implicit_of(b)
    Fv = implicit_vec(b)
    out = []
    for pl in polyline_curve(a, view, n=600):
        vals = list(Fv(pl)) if Fv is not None else [Fb(p) for p in pl]
        for i in range(len(pl) - 1):
            v0, v1 = vals[i], vals[i + 1]
            if not (np.isfinite(v0) and np.isfinite(v1)): continue
            if v0 == 0 or v0 * v1 < 0:
                p0, p1 = pl[i], pl[i + 1]; f0 = v0
                for _ in range(60):
                    pm = (p0 + p1) / 2; fm = Fb(pm)
                    if f0 * fm <= 0: p1 = pm
                    else: p0, f0 = pm, fm
                p = (p0 + p1) / 2
                # polish onto both curves (Newton on (Fa, Fb)) when a has an implicit form
                try:
                    Fa = implicit_of(a)
                    for _ in range(8):
                        e = 1e-6
                        J = np.array([[(Fa(p + V(e, 0)) - Fa(p - V(e, 0))) / (2 * e), (Fa(p + V(0, e)) - Fa(p - V(0, e))) / (2 * e)],
                                      [(Fb(p + V(e, 0)) - Fb(p - V(e, 0))) / (2 * e), (Fb(p + V(0, e)) - Fb(p - V(0, e))) / (2 * e)]])
                        r = np.array([Fa(p), Fb(p)])
                        if np.linalg.cond(J) > 1e9: break
                        p = p - np.linalg.solve(J, r)
                except GeoFail:
                    pass
                if not any(norm(p - q) < 1e-7 for q in out): out.append(p)
        # tangential contacts (no sign change): local minima of |F| that reach zero
        av = np.abs(np.array([v if np.isfinite(v) else np.inf for v in vals]))
        for i in range(1, len(pl) - 1):
            if av[i] <= av[i - 1] and av[i] <= av[i + 1] and av[i] < 1e-2 * (1 + norm(pl[i])):
                if isinstance(a, Graph):
                    from scipy.optimize import minimize_scalar
                    r = minimize_scalar(lambda x: abs(Fb(V(x, float(a.f(x))))), bounds=(pl[i - 1][0], pl[i + 1][0]), method="bounded",
                                        options={"xatol": 1e-12})
                    p = V(r.x, float(a.f(r.x))); ok = abs(Fb(p)) < 1e-6 * (1 + norm(p))
                else:
                    p = pl[i]; ok = av[i] < 1e-4
                if ok and not any(norm(p - q) < 1e-5 * (1 + norm(p)) for q in out): out.append(p)
    return out

def on_object_residual(p, obj):
    if isinstance(obj, Line):
        r = [obj.dist(p)]
        if obj.kind in ("segment", "vector", "ray"):
            t = obj.param(p); L = norm(obj.d)
            r.append(max(0.0, -t) * L + (max(0.0, t - 1) * L if obj.kind != "ray" else 0.0))
        else:
            r.append(0.0)
        return r
    if isinstance(obj, Circle):
        r = [norm(p - obj.c) - obj.r]
        if obj.n is not None: r.append(float(np.dot(p - obj.c, unit(obj.n))))
        else: r.append(0.0)
        return r
    if isinstance(obj, Arc):
        c = obj.circ; t = c.angle_of(p)
        while t < obj.t0: t += 2 * math.pi
        while t > obj.t0 + 2 * math.pi: t -= 2 * math.pi
        out = 0.0 if t <= obj.t1 else min(t - obj.t1, obj.t0 + 2 * math.pi - t) * c.r
        return [norm(p - c.c) - c.r, out]
    if isinstance(obj, Plane):
        return [float(np.dot(p - obj.p, unit(obj.n))), 0.0]
    if isinstance(obj, Sphere):
        return [norm(p - obj.c) - obj.r, 0.0]
    if isinstance(obj, (Graph, Implicit)):
        return [implicit_of(obj)(p), 0.0]
    raise GeoFail(f"on(point, {type(obj).__name__}) is not supported")
