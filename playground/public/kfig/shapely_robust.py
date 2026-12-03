"""Shapely helpers for xsec shadows (native GEOS + Pyodide WASM)."""
from __future__ import annotations

import math
import os

from . import runtime

GRID = 1e-5 if runtime.PYODIDE else 1e-6


def is_pyodide() -> bool:
    import sys

    return sys.platform == "emscripten" or runtime.PYODIDE or os.environ.get("KFIG_PYODIDE") == "1"


def _snap(v: float) -> float:
    if not math.isfinite(v):
        return v
    return round(v / GRID) * GRID


def snap_coord(xy):
    x, y = float(xy[0]), float(xy[1])
    return (_snap(x), _snap(y))


def robust_polygon(ring):
    from shapely.geometry import Polygon
    from shapely import make_valid

    coords = [snap_coord(q) for q in ring]
    if len(coords) < 3:
        return None
    pg = Polygon(coords)
    if not pg.is_valid:
        pg = make_valid(pg)
    try:
        pg = pg.buffer(0)
    except Exception:
        return None
    if pg.is_empty or pg.area <= 0:
        return None
    return pg


def _union_pair(a, b):
    from shapely.ops import unary_union

    try:
        return a.union(b)
    except Exception:
        try:
            return unary_union([a.buffer(0), b.buffer(0)])
        except Exception:
            try:
                from shapely import set_precision

                ga = set_precision(a, grid_size=GRID)
                gb = set_precision(b, grid_size=GRID)
                return ga.union(gb).buffer(0)
            except Exception:
                return None


def incremental_union(polys):
    acc = None
    for p in polys:
        if p is None or p.is_empty:
            continue
        try:
            q = p.buffer(0)
        except Exception:
            continue
        if q.is_empty or q.area <= 0:
            continue
        if acc is None:
            acc = q
            continue
        merged = _union_pair(acc, q)
        if merged is not None and not merged.is_empty:
            acc = merged
    if acc is None:
        return None
    try:
        return acc.buffer(0)
    except Exception:
        return acc


def safe_unary_union(polys):
    clean = []
    for p in polys:
        if p is None:
            continue
        try:
            q = p.buffer(0)
            if not q.is_empty and q.area > 0:
                clean.append(q)
        except Exception:
            continue
    if not clean:
        return None
    if len(clean) == 1:
        return clean[0]
  # Pyodide GEOS: never unary_union the full batch — union incrementally.
    if is_pyodide():
        return incremental_union(clean)
    from shapely.ops import unary_union

    try:
        return unary_union(clean).buffer(0)
    except Exception:
        return incremental_union(clean)


def point_in_polygon(pt, ring):
    x, y = float(pt[0]), float(pt[1])
    inside = False
    j = len(ring) - 1
    for i in range(len(ring)):
        xi, yi = float(ring[i][0]), float(ring[i][1])
        xj, yj = float(ring[j][0]), float(ring[j][1])
        cross = (yj - yi) * (x - xi) - (xj - xi) * (y - yi)
        if ((yi > y) != (yj > y)) and cross > 0:
            inside = not inside
        j = i
    return inside


def convex_hull_ring(pts2d):
    pts = [snap_coord(p) for p in pts2d]
    pts = sorted(set(pts))
    if len(pts) <= 2:
        return [list(p) for p in pts]

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lower = []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    upper = []
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    hull = lower[:-1] + upper[:-1]
    return [list(p) for p in hull]


def clip_line_footprint(pts2d, ring, n=32):
    """Clip a 2D polyline to parts outside a polygon footprint (pure Python)."""
    import numpy as np

    if len(pts2d) < 2 or len(ring) < 3:
        return [pts2d]
    pts = [np.asarray(p, float) for p in pts2d]
    segs = []
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        ts = np.linspace(0.0, 1.0, n)
        outside = [not point_in_polygon(a + t * (b - a), ring) for t in ts]
        j = 0
        while j < n:
            if not outside[j]:
                j += 1
                continue
            k = j
            while k + 1 < n and outside[k + 1]:
                k += 1
            segs.append([a + ts[j] * (b - a), a + ts[k] * (b - a)])
            j = k + 1
    return segs if segs else [pts2d]


def prep_shadow(shadow):
    if shadow is None or shadow.is_empty:
        return shadow
    try:
        sh = shadow.buffer(0)
        if is_pyodide():
            return sh
        return sh.buffer(-1e-3 * max(1e-9, sh.bounds[2] - sh.bounds[0]))
    except Exception:
        return shadow


def _shadow_exterior_ring(shadow):
    if shadow is None:
        return None
    try:
        if getattr(shadow, "is_empty", False):
            return None
        g = shadow
        if hasattr(g, "geoms"):
            g = max((x for x in g.geoms if not x.is_empty), key=lambda x: x.area, default=None)
        if g is None:
            return None
        if hasattr(g, "exterior"):
            return [list(c) for c in g.exterior.coords]
    except Exception:
        return None
    return None


def _clip_line_python(pts2d, shadow, n=48):
    """Clip polyline to parts outside shadow using point sampling (no GEOS difference)."""
    import numpy as np

    if shadow is None or getattr(shadow, "is_empty", True) or len(pts2d) < 2:
        return [pts2d]
    sh = prep_shadow(shadow)
    ring = _shadow_exterior_ring(sh) if is_pyodide() else None
    if ring and len(ring) >= 3:
        pts = [np.asarray(p, float) for p in pts2d]
        segs = []
        for i in range(len(pts) - 1):
            a, b = pts[i], pts[i + 1]
            ts = np.linspace(0.0, 1.0, n)
            inside = [point_in_polygon(a + t * (b - a), ring) for t in ts]
            run = [a]
            cur_out = not inside[0]
            for j, t in enumerate(ts[1:], start=1):
                p = a + t * (b - a)
                out = not inside[j]
                if out != cur_out:
                    run.append(p)
                    if len(run) > 1:
                        segs.append(run)
                    run = [p]
                    cur_out = out
                else:
                    run.append(p)
            if len(run) > 1:
                segs.append(run)
        return segs if segs else [pts2d]

    from shapely.geometry import Point
    from shapely.prepared import prep

    try:
        shp = prep(sh)
    except Exception:
        return [pts2d]
    pts = [np.asarray(p, float) for p in pts2d]
    segs = []
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        ts = np.linspace(0, 1, n)
        inside = []
        for t in ts:
            p = a + t * (b - a)
            try:
                inside.append(shp.intersects(Point(float(p[0]), float(p[1]))))
            except Exception:
                try:
                    inside.append(shp.contains(Point(float(p[0]), float(p[1]))))
                except Exception:
                    inside.append(False)
        if not inside:
            continue
        run = [a]
        cur_out = not inside[0]
        for j, t in enumerate(ts[1:], start=1):
            p = a + t * (b - a)
            out = not inside[j]
            if out != cur_out:
                run.append(p)
                if len(run) > 1:
                    segs.append(run)
                run = [p]
                cur_out = out
            else:
                run.append(p)
        if len(run) > 1:
            segs.append(run)
    return segs if segs else [pts2d]


def line_coords_after_difference(pts2d, shadow):
    if is_pyodide():
        return _clip_line_python(pts2d, shadow)

    from shapely.geometry import LineString, MultiLineString

    if shadow is None or shadow.is_empty or len(pts2d) < 2:
        return [pts2d]
    ring = [snap_coord(q) for q in pts2d]
    ls = LineString(ring)
    try:
        sh = prep_shadow(shadow)
        g = ls.difference(sh)
        out = []
        geoms = list(g.geoms) if isinstance(g, MultiLineString) else [g]
        for piece in geoms:
            if piece.is_empty or piece.length < 1e-9:
                continue
            out.append([list(c) for c in piece.coords])
        if out:
            return out
    except Exception:
        pass
    return _clip_line_python(pts2d, shadow)