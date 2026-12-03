"""Shapely helpers that tolerate Pyodide GEOS (snap grid, buffer(0), fallbacks)."""
from __future__ import annotations

import math

GRID = 1e-7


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
        from shapely import set_precision

        pg = set_precision(pg, grid_size=GRID)
    except Exception:
        pass
    pg = pg.buffer(0)
    if pg.is_empty or pg.area <= 0:
        return None
    return pg


def safe_unary_union(polys):
    from shapely.ops import unary_union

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
    try:
        return unary_union(clean).buffer(0)
    except Exception:
        acc = clean[0]
        for p in clean[1:]:
            try:
                acc = acc.union(p)
            except Exception:
                try:
                    acc = unary_union([acc.buffer(0), p.buffer(0)])
                except Exception:
                    return acc
        try:
            return acc.buffer(0)
        except Exception:
            return acc


def prep_shadow(shadow):
    if shadow is None or shadow.is_empty:
        return shadow
    try:
        sh = shadow.buffer(0)
        try:
            from shapely import set_precision

            sh = set_precision(sh, grid_size=GRID)
        except Exception:
            pass
        return sh.buffer(-1e-3 * max(1e-9, sh.bounds[2] - sh.bounds[0]))
    except Exception:
        return shadow


def line_coords_after_difference(pts2d, shadow):
    """Return list of coordinate lists for pieces of a 2D polyline minus shadow."""
    from shapely.geometry import LineString, MultiLineString

    if shadow is None or shadow.is_empty or len(pts2d) < 2:
        return [pts2d]
    ring = [snap_coord(q) for q in pts2d]
    ls = LineString(ring)
    try:
        sh = prep_shadow(shadow)
        g = ls.difference(sh)
    except Exception:
        return [pts2d]
    out = []
    geoms = list(g.geoms) if isinstance(g, MultiLineString) else [g]
    for piece in geoms:
        if piece.is_empty or piece.length < 1e-9:
            continue
        out.append([list(c) for c in piece.coords])
    return out if out else []