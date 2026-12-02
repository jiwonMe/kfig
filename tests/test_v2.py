"""v2 vocabulary: depicted params, implicit products, tangency with curves, polygons, spheres, cross-section solids,
illustration assets, Hangul text, captions, label placement."""
import math, os, sys, re
import numpy as np
import pytest
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, HERE)
from kfig.model import build
from kfig.errors import KFigError
from kfig.cli import run

def solve(text):
    p = build(text)[0]; return p, p.solve()

def render(tmp_path, text, name="t"):
    f = tmp_path / f"{name}.kfig"; f.write_text(text)
    res = run(str(f), outdir=str(tmp_path / name), render=True)
    assert res["ok"], res["errors"]
    svg = open(tmp_path / name / f"{name}.svg").read()
    return res, svg

def test_param_depicted_value():
    _, env = solve("param t in (0.1, 3) ~ 2.2\nA = (0, 0)\nB = (t, 0)\nsegment(A, B)")
    assert abs(env["t"] - 2.2) < 0.05

def test_param_depicted_value_yields_to_facts():
    _, env = solve("param t in (0.1, 3) ~ 2.2\nA = (0, 0)\nB = (t, 0)\n|AB| = 1")
    assert abs(env["t"] - 1) < 1e-4

def test_implicit_product_with_number_names():
    _, env = solve("t = 3\nk = t (t + 1)\nA = (0, 0)")
    assert abs(env["k"] - 12) < 1e-9

def test_coordinate_of_number_is_error():
    with pytest.raises(KFigError) as e:
        solve("t = 3\nk = x(t)\nA = (0, 0)")
    assert "point" in str(e.value).lower() or "hint" in str(e.value).lower()

def test_touches_line_graph():
    p, env = solve("f(x) = x^2\naxes()\nc = graph(f, -2, 2)\nparam m in (0.5, 4)\nA = (0, -1)\nB = (1, m - 1)\nl = line(A, B)\ntouches(l, c)")
    # y = m x - 1 tangent to y = x^2  <=>  m^2 = 4
    assert abs(env["m"] - 2) < 1e-3

def test_inside_polygon():
    _, env = solve("A = (0, 0)\nB = (4, 0)\nC = (0, 4)\ninside(P, polygon(A, B, C))\nprefer x(P) > 3")
    P = env["P"]; assert P[0] > 0 and P[1] > 0 and P[0] + P[1] < 4

def test_sphere_and_section():
    _, env = solve("figure space\nO = (0, 0, 0)\ns = sphere(O, 3)\np = plane((0, 0, 1), (1, 0, 1), (0, 1, 1))\nc = section(p, s)\non(P, c)")
    P = env["P"]
    assert abs(np.linalg.norm(P) - 3) < 1e-4 and abs(P[2] - 1) < 1e-4
    assert abs(env["c"].r - math.sqrt(8)) < 1e-6

def test_on_sphere():
    _, env = solve("figure space\nO = (0, 0, 0)\ns = sphere(O, 2)\non(P, s)\nz(P) > 1")
    assert abs(np.linalg.norm(env["P"]) - 2) < 1e-4 and env["P"][2] > 1

def test_cuboid_size():
    _, env = solve("figure space\ncuboid(A, B, C, D, E, F, G, H, size=(3, 2, 1))")
    L = sorted([np.linalg.norm(env["B"] - env["A"]), np.linalg.norm(env["D"] - env["A"]), np.linalg.norm(env["E"] - env["A"])])
    assert np.allclose(L, [1, 2, 3], atol=1e-4)

def test_crosssection_renders(tmp_path):
    _, svg = render(tmp_path, "figure space angle=55 depth=0.9\naxes(x=[-0.5, 3], y=[-0.4, 3])\nf(x) = sqrt(x) + 1\n"
                    "crosssection(f, 1, 2, shape=\"square\", at=[1.5])\npcurve(t, (t, f(t), 0), 0.2, 2.8)")
    assert svg.count("<path") > 20

@pytest.mark.parametrize("shape", ["square", "triangle", "righttriangle", "semicircle", "rectangle"])
def test_crosssection_shapes(tmp_path, shape):
    render(tmp_path, f"figure space\nf(x) = 1 + x/2\ncrosssection(f, 0, 2, shape=\"{shape}\")", name=shape)

def test_orth_view_sphere(tmp_path):
    render(tmp_path, "figure space view=orth elev=18 azim=-30\nO = (0, 0, 0)\ns = sphere(O, 3)\non(P, s)\nz(P) > 1\nsegment(O, P)")

@pytest.mark.parametrize("src", [
    "bag(white=[1, 2], black=[3, 4, 5], caption=\"[주머니 A]\")",
    "bag(white=3, black=2)\nbag(cards=[1, 2, 3])",
    "balls(white=[1, 2, 3], black=[4], cluster=true)",
    "cards([\"1\", \"2\", \"3\"], tilt=true)",
    "cards([\"A\", \"B\"], captions=[\"첫째\", \"둘째\"], arrows=true)",
    "dice()", "dice(3)",
    "coins([\"앞면\", \"뒷면\"])",
    "chairs([1, 2, 3])",
    "boxes([\"A\", \"B\"], gray=6)",
    "flipcard(\"A\", \"B\")",
    "roundtable(5)", "roundtable(6, seats=white)"])
def test_assets_render(tmp_path, src):
    render(tmp_path, src, name="a")

def test_hangul_text_injected(tmp_path):
    _, svg = render(tmp_path, "bag(white=[1], caption=\"주머니\")")
    assert "주머니" in svg and "<text" in svg

def test_roundtable_seat_colour(tmp_path):
    _, svg = render(tmp_path, "roundtable(4, seats=white)", name="w")
    assert "#d4d4d4" not in svg.lower()

def test_caption_left(tmp_path):
    res, svg = render(tmp_path, "figure caption=\"R_1\" caption_at=left\nsquare(A, B, C, D)")
    sub = open(tmp_path / "t" / "t.style").read()
    m = re.search(r'string: "R_1"\s*\n\s*center: \(([-\d.]+), ([-\d.]+)\)', sub)
    xs = [float(v) for v in re.findall(r"\(([-\d.]+), [-\d.]+\)", sub)]
    assert m and float(m.group(1)) <= min(xs) + 1e-6

def test_ytick_avoids_guide(tmp_path):
    """a horizontal guide from a point left of the y-axis must not run through the y tick label"""
    from kfig.scene import Scene
    from kfig.render import build_px, layout
    p = build("axes(x=[-3, 2], y=[-1, 3])\nP = (-2, 1.5)\ndot(P)\nguide(P)\nytick(1.5, \"k\")")[0]; p.solve()
    prims, pts, labels, dots, hol = build_px(Scene(p)); layout(prims, pts, labels, dots, hol)
    L = [L for L in labels if L.kind == "ytick"][0]
    for pr in prims:
        if pr.dash and abs(pr.pts[0][1] - pr.pts[-1][1]) < 1e-6:        # the horizontal guide
            x0, x1 = sorted([pr.pts[0][0], pr.pts[-1][0]]); gy = pr.pts[0][1]
            hits_y = abs(L.center[1] - gy) < L.h / 2
            hits_x = L.center[0] + L.w / 2 > x0 and L.center[0] - L.w / 2 < x1
            assert not (hits_x and hits_y)

def test_y_axis_label_left_of_arrow(tmp_path):
    from kfig.scene import Scene
    from kfig.render import build_px, layout
    p = build("axes(x=[-1, 2], y=[-1, 2])\nf(x) = x\ngraph(f)")[0]; p.solve()
    prims, pts, labels, dots, hol = build_px(Scene(p)); layout(prims, pts, labels, dots, hol)
    L = [L for L in labels if L.kind == "axis" and L.data["dir"] == "y"][0]
    assert L.center[0] < L.data["p"][0]

def test_dimension_arc(tmp_path):
    _, svg = render(tmp_path, "polygon(A, B, C)\n|AB| = 4\n|AC| = 5\nangle(B, A, C) = 1.2\ndimension(A, B, \"4\")", name="dim")
    assert "stroke-dasharray" in svg or "dasharray" in svg

def test_dimension_bulges_outward():
    from kfig.scene import Scene
    p = build("A = (0, 0)\nB = (4, 0)\nC = (2, 3)\npolygon(A, B, C)\ndimension(A, B, \"4\")")[0]; p.solve()
    sc = Scene(p)
    arcs = [pr for pr in sc.prims if pr.dash]
    assert arcs and min(pt[1] for pr in arcs for pt in pr.pts) < -0.3     # below AB, away from C

def test_chairs_round(tmp_path):
    render(tmp_path, "chairs([\"3\", \"2\", \"\", \"\", \"1\", \"6\"])", name="ch")

def test_vertical_line_label_at_foot():
    from kfig.scene import Scene
    from kfig.render import build_px, layout
    p = build("axes(x=[-1, 4], y=[-1, 5])\nl = line((2, 0), (2, 1))\nlabel(l, \"x=2\")")[0]; p.solve()
    prims, pts, labels, dots, hol = build_px(Scene(p)); layout(prims, pts, labels, dots, hol)
    L = [L for L in labels if L.tex == "x=2"][0]
    assert L.center[1] < L.data["foot"][1] and abs(L.center[0] - L.data["foot"][0]) < L.w + 8

def test_coord_view_axes_directions():
    from kfig.scene import Proj
    p = build("figure space view=coord\nA = (1, 0, 0)")[0]
    P = Proj(p)
    x2, y2, z2 = (P.M @ np.eye(3)).T
    assert x2[0] < 0 and x2[1] < 0 and y2[0] > 0 and abs(y2[1]) < 1e-9 and z2[1] > 0

def test_etc_marks(tmp_path):
    _, svg = render(tmp_path, "figure caption=\"R_1\" caption_at=left\nsquare(A, B, C, D)\nfigure caption=\"R_2\" caption_at=left etc=true\nsquare(A, B, C, D)", name="etc")
    sty = open(tmp_path / "etc" / "etc.style").read()
    assert sty.count("vdots") == 2

def test_xsec_floor_lines():
    from kfig.scene import Scene
    p = build("figure space\nf(x) = 1 + x/2\ncrosssection(f, 0, 2)")[0]; p.solve()
    sc = Scene(p)
    assert sum(1 for pr in sc.prims if len(pr.pts) == 2 and pr.dash is None) >= 2

def test_sphere_union_dashed_inner_outline():
    from kfig.scene import Scene
    p = build("figure space\nA = (0, 0, 0)\nB = (3, 0, 0)\nsphere(A, 2)\nsphere(B, 2)")[0]; p.solve()
    sc = Scene(p)
    assert any(pr.dash for pr in sc.prims if len(pr.pts) > 5)
    assert any(not pr.dash and pr.width > 0 for pr in sc.prims if len(pr.pts) > 5)

def test_space_origin_label_once():
    from kfig.scene import Scene
    p = build("figure space view=orth azim=-135 elev=20\nO = (0, 0, 0)\nsphere(O, 3)\naxes(x=[-4, 5], y=[-4, 5], z=[-4, 5])")[0]; p.solve()
    sc = Scene(p)
    assert sum(1 for L in sc.labels if L.kind in ("origin", "point") and "O" in L.tex) == 1

def test_leader_label(tmp_path):
    _, svg = render(tmp_path, "figure space\nA = (0, 0, 0)\nc = circle(A, 2, normal=(0, 0, 1))\nlabel(c, \"C\", dir=bottomright) leader", name="ld")
    assert svg.count("<path") >= 3
    from kfig.scene import Scene
    p = build("figure space\nA = (0, 0, 0)\nc = circle(A, 2, normal=(0, 0, 1))\nlabel(c, \"C\", dir=bottomright) leader")[0]; p.solve()
    assert any(it[0] == "leader" for it in Scene(p).math_items)

def test_axis_scales():
    from kfig.scene import Proj
    p = build("figure space xscale=2 zscale=0.5\nA = (0, 0, 0)")[0]
    P = Proj(p); P0 = Proj(build("figure space\nA = (0, 0, 0)")[0])
    import numpy as np
    assert np.allclose(P([1, 0, 0]), 2 * P0([1, 0, 0])) and np.allclose(P([0, 0, 1]), 0.5 * P0([0, 0, 1]))
    assert np.allclose(P.M @ P.w, 0)

def test_xsec_floor_lines_visible_through():
    from kfig.scene import Scene
    from shapely.geometry import LineString
    p = build("figure space angle=60 depth=1\nf(x) = 1 + x/2\ncrosssection(f, 0, 2)\nline((1, -1, 0), (1, 3, 0))")[0]; p.solve()
    sc = Scene(p); sh = sc.xsec_shadow.buffer(-0.02)
    import numpy as np
    a, b = sc.P(np.array([1.0, -1, 0])), sc.P(np.array([1.0, 3, 0])); d = (b - a) / np.linalg.norm(b - a)
    on = lambda q: abs(d[0] * (q - a)[1] - d[1] * (q - a)[0]) < 1e-6
    segs = [pr for pr in sc.prims if pr.fill is None and len(pr.pts) >= 2 and all(on(q) for q in pr.pts)]
    assert segs                                          # the line is still drawn outside the solid
    assert sum(LineString(pr.pts).intersection(sh).length for pr in segs) > 0   # KICE: visible through the solid

def test_sheet_occludes():
    from kfig.scene import Scene
    src = ("figure space view=orth azim=-20 elev=25\n"
           "polygon((-5, -5, 0), (5, -5, 0), (5, 5, 0), (-5, 5, 0)) sheet\n"
           "segment((0, 0, -3), (0, 0, 3))")
    p = build(src)[0]; p.solve(); sc = Scene(p)
    assert any(pr.dash for pr in sc.prims if len(pr.pts) >= 2)       # the part below the sheet is dashed
    assert any(not pr.dash and pr.fill is None and len(pr.pts) >= 2 and pr.pts[:, 1].max() > 1 for pr in sc.prims)

def test_plain_point_label_roman():
    from kfig.scene import Scene
    p = build("figure\nA = (0, 0)\nB = (1, 0)\nsegment(A, B)\nlabel(A, \"A\")")[0]; p.solve()
    assert any(L.tex == r"\mathrm{A}" for L in Scene(p).labels)

def test_cards_wave_sharp(tmp_path):
    _, svg = render(tmp_path, 'cards(["1", "2"], shape="tall", corner="sharp", pattern="wave")', name="cw")
    assert svg.count("<path") > 20                       # wave arcs drawn

def test_boxes_inner_edges():
    from kfig.assets import Art, boxes
    from kfig.scene import Prim, Label, STYLE
    A = Art(Prim, Label, STYLE); boxes(A, ["1"], depth=1.5)
    assert sum(1 for p in A.prims if len(p.pts) == 2 and p.fill is None) >= 2

def test_chairs_frame():
    from kfig.assets import Art, chairs
    from kfig.scene import Prim, Label, STYLE
    A = Art(Prim, Label, STYLE); chairs(A, ["1", "", "3", "4"])
    assert sum(1 for p in A.prims if p.stroke == "#3a3a3a") >= 4 * 5   # tube frame per chair

def test_plane_plane_perpendicular():
    p = build("figure space\nA = (0, 0, 0)\nB = (1, 0, 0)\nC = (0, 1, 0)\nparam t in (-3, 3)\nD = (0, t, 1)\n"
              "perpendicular(plane(A, B, D), plane(A, B, C))")[0]
    p.solve(); env = p.env_from(p.x)
    assert abs(env["D"][1]) < 1e-4                       # plane ABD must be vertical

def test_sphere_round_in_oblique():
    from kfig.scene import Scene
    import numpy as np
    p = build("figure space angle=40 depth=0.5\nA = (0, 0, 0)\nsphere(A, 2)")[0]; p.solve()
    sc = Scene(p)
    big = max((pr for pr in sc.prims if len(pr.pts) > 100 and pr.fill is None), key=lambda q: len(q.pts))
    q = big.pts[:-1]; r = np.linalg.norm(q - q.mean(0), axis=1)
    assert r.max() - r.min() < 1e-6 * r.max() + 1e-9

def test_dimension_radius_bulges_up():
    from kfig.scene import Scene
    p = build("O = (0, 0)\nP = (-3, 0)\ncircle(O, 3)\nsegment(O, P)\nhide(P)\ndimension(P, O, \"R\")")[0]; p.solve()
    sc = Scene(p)
    arcs = [pr for pr in sc.prims if pr.dash]
    assert arcs and max(pt[1] for pr in arcs for pt in pr.pts) > 0.3

def test_semicircle_cap_hidden_arc():
    from kfig.scene import Scene
    p = build("figure space angle=47 depth=0.7\nf(x) = 1 + 2x\ncrosssection(f, 0.2, 1.2, shape=\"semicircle\")")[0]; p.solve()
    sc = Scene(p)
    assert any(pr.dash and len(pr.pts) > 3 for pr in sc.prims)      # part of the small cap's arc is dashed

def test_great_circle_thin():
    from kfig.scene import Scene, STYLE
    p = build("figure space view=orth elev=14 azim=-90\nO = (0, 0, 0)\nsphere(O, 6)\ncircle(O, 6, normal=(0, 0, 1))")[0]; p.solve()
    sc = Scene(p)
    assert any(abs(pr.width - STYLE["thin"]) < 1e-9 and not pr.dash for pr in sc.prims)

def test_xsec_y_axis_runs_past_solid():
    from kfig.scene import Scene
    import numpy as np
    p = build("figure space angle=47 depth=0.7\naxes(x=[-0.5, 3], y=[-0.5, 1])\nf(x) = 1 + 2x\ncrosssection(f, 0.2, 1.2, shape=\"square\")")[0]; p.solve()
    sc = Scene(p)
    top_solid = float(sc.P(np.array([1.2, 3.4, 3.4]))[1])
    tips = [float(it[1][1][1]) for it in sc.math_items if it[0] == "arrow"]
    assert max(tips) >= top_solid

def test_angle_mark_and_its_label_merge():
    from kfig.scene import Scene
    src = "figure\nA = (0, 0)\nB = (3, 0)\nC = (1, 2)\npolygon(A, B, C)\nangle(B, A, C)\nlabel(angle(B, A, C), \"\\theta\")"
    p = build(src)[0]; p.solve()
    marks = [it for it in Scene(p).math_items if it[0] == "anglemark"]
    assert len(marks) == 1 and marks[0][3] == "\\theta"      # one arc, carrying the label

def test_mirror_flag_flips_page_x():
    from kfig.render import build_px
    from kfig.scene import Scene
    src = "figure%s\nA = (0, 0)\nB = (3, 0)\nC = (1, 2)\npolygon(A, B, C)"
    xs = []
    for flag in ("", " mirror"):
        p = build(src % flag)[0]; p.solve()
        _, pts, _, _, _ = build_px(Scene(p))
        xs.append(float(pts["B"][0] - pts["A"][0]))
    assert xs[0] * xs[1] < 0 and abs(abs(xs[0]) - abs(xs[1])) < 1e-6

def test_fraction_label_width_counts_macros_as_glyphs():
    from kfig.scene import tex_size
    assert tex_size(r"\frac{2}{3}\pi", 16)[0] < 24
    assert tex_size(r"\frac{\sqrt{3}}{2}", 16)[0] < 24

def test_ray_clearance():
    from kfig.render import ray_clearance
    from kfig.scene import Prim
    assert abs(ray_clearance([Prim([[10, -5], [10, 5]])], np.array([0.0, 0.0]), np.array([1.0, 0.0])) - 10) < 1e-9
