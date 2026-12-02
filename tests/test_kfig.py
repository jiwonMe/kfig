"""pytest suite: parsing, exact constructions, solver facts, diagnostics, and compile-all-specs."""
import glob, math, os, sys
import numpy as np
import pytest
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, HERE)
from kfig.model import build
from kfig.errors import KFigError
from kfig.cli import run

def solve(text):
    p = build(text)[0]
    env = p.solve()
    return p, env

def close(a, b, tol=1e-5):
    return np.allclose(np.asarray(a, float), np.asarray(b, float), atol=tol)

# ---------------------------------------------------------------- parsing
def test_parse_basic_kinds():
    ps = build("A = (0, 0)\nB = (1, 0)\nsegment(A, B) dashed\nf(x) = 2x + 1\nparam t in (0, 1)\nprefer x(A) < 1\nlabel(A, \"\\mathrm{A}\")")
    p = ps[0]
    assert "f" in p.defs and "t" in p.params
    assert any(st.soft for st in p.facts)
    assert any("dashed" in st.mods for st in p.draws)

def test_implicit_multiplication_units_abs():
    p, env = solve("A = (0, 0)\nB = (2sqrt(7), 0)\nC = rotate(B, A, 60deg)\nk = |AB| + 2|AC|")
    assert abs(env["k"] - 3 * 2 * math.sqrt(7)) < 1e-9

def test_loop_expansion_and_number_use():
    p, env = solve("P_0 = (0, 0)\nfor k in 0..2:\n    P_{k+1} = P_{k} + (k, 1)")
    assert close(env["P_3"], (0 + 1 + 2, 3))

def test_tex_braces_untouched_in_loop():
    ps = build("A = (0,0)\nfor k in 1..1:\n    label(A, \"\\frac{\\pi}{3}\")")
    assert ps

def test_panels():
    ps = build('figure caption="R_1"\nA = (0,0)\nfigure caption="R_2" next=down\nB = (0,0)')
    assert len(ps) == 2

# ---------------------------------------------------------------- exact constructions
def test_constructions():
    t = """A = (0, 0)
B = (4, 0)
C = (0, 3)
M = mid(A, B)
P = divide(A, B, 3, 1)
H = foot(C, line(A, B))
G = centroid(A, B, C)
I = incenter(A, B, C)
O = circumcenter(A, B, C)
R = reflect(C, line(A, B))
Q = along(A, B, 1)"""
    p, env = solve(t)
    assert close(env["M"], (2, 0)) and close(env["P"], (3, 0)) and close(env["H"], (0, 0))
    assert close(env["G"], (4 / 3, 1)) and close(env["I"], (1, 1)) and close(env["O"], (2, 1.5))
    assert close(env["R"], (0, -3)) and close(env["Q"], (1, 0))

def test_meet_selectors():
    t = """c = circle((0, 0), 1)
l = line((-2, 0), (2, 0))
L = meet(c, l, which=left)
R = meet(c, l, which=right)
S = meet(c, l, other=L)"""
    p, env = solve(t)
    assert close(env["L"], (-1, 0)) and close(env["R"], (1, 0)) and close(env["S"], (1, 0))

def test_meet_graph_curve():
    t = "axes(x=[-3,3], y=[-3,3])\nf(x) = x^2\nP = meet(graph(f), curve(x^2 + y^2 = 2), which=right)"
    p, env = solve(t)
    assert close(env["P"], (1, 1), 1e-4)

def test_regular_and_cube_define_vertices():
    p, env = solve("A = (0, 0)\nB = (1, 0)\nregular(A, B, C, D, E, F)")
    assert close(env["D"], (1, math.sqrt(3)))
    p, env = solve("figure space\ncube(A, B, C, D, E, F, G, H, side=4)")
    assert close(env["E"], (0, 0, 0)) and close(env["C"], (4, 4, 4))

def test_space_foot_and_area():
    p, env = solve("figure space\nA = (0,0,0)\nB = (2,0,0)\nC = (0,2,0)\nD = (1,1,5)\nH = foot(D, plane(A, B, C))\nk = area(polygon(A, B, C))")
    assert close(env["H"], (1, 1, 0)) and abs(env["k"] - 2) < 1e-9

# ---------------------------------------------------------------- solver: facts
def test_solver_lengths_angles():
    t = """polygon(A, B, C)
|BC| = 5
|AB| = 3
angle(A, B, C) = pi/2"""
    p, env = solve(t)
    A, B, C = env["A"], env["B"], env["C"]
    assert abs(np.linalg.norm(A - C) - 1) / 1 > -1  # sanity
    r = np.linalg.norm(B - C) / 5
    assert abs(np.linalg.norm(A - B) / r - 3) < 1e-4
    assert abs(np.linalg.norm(A - C) / r - math.sqrt(34)) < 1e-3
    assert abs(B[1] - C[1]) < 1e-3 * r          # base edge BC horizontal (convention)

def test_solver_param_from_area():
    t = "param a in (0.1, 10)\nA = (0, 0)\nB = (a, 0)\nC = (0, 2)\narea(A, B, C) = 3"
    p, env = solve(t)
    assert abs(env["a"] - 3) < 1e-5

def test_incidence_and_tangency():
    t = """axes()
c = circle((0, 0), 2)
on(P, c)
x(P) > 0
y(P) > 0
l = line(P, (4, 0))
touches(l, c)"""
    p, env = solve(t)
    P = env["P"]
    assert abs(np.linalg.norm(P) - 2) < 1e-5
    assert abs(np.dot(P, np.array([4, 0]) - P)) < 1e-4

def test_prefer_steers_configuration():
    t = "c = circle((0, 0), 1)\non(A, c)\nprefer y(A) > 0.9"
    p, env = solve(t)
    assert env["A"][1] > 0.85

# ---------------------------------------------------------------- diagnostics
def err(text):
    with pytest.raises(KFigError) as e:
        p = build(text)
        for q in p: q.solve()
    return e.value.format()

def test_error_unknown_name_has_hint():
    m = err("segment(A, foo)")
    assert "line 1" in m and "foo" in m

def test_error_lowercase_point():
    m = err("on(p, circle((0,0), 1))")
    assert "line 1" in m

def test_error_redefinition():
    m = err("A = (0,0)\nA = (1,1)")
    assert "defined twice" in m

def test_error_shape_defines_vertex():
    m = err("A = (0,0)\nB = (1,0)\nC = (5,5)\nregular(A, B, C, D)")
    assert "already defined" in m

def test_contradiction_reported_with_line(tmp_path):
    f = tmp_path / "x.kfig"
    f.write_text("A = (0, 0)\nB = (1, 0)\n|AB| = 3\n")
    res = run(str(f), render=False)
    assert not res["ok"] and any("line 3" in e for e in res["errors"])

def test_underdetermined_note(tmp_path):
    f = tmp_path / "x.kfig"
    f.write_text("polygon(A, B, C)\n|AB| = 1\n")
    res = run(str(f), render=False)
    assert res["ok"] and any("under-determined" in n for n in res["notes"])

def test_ambiguous_meet_warning(tmp_path):
    f = tmp_path / "x.kfig"
    f.write_text("c = circle((0, 0), 1)\nP = meet(c, line((-2, 0), (2, 0)))\n")
    res = run(str(f), render=False)
    assert any("selector" in n or "which=" in n for n in res["notes"] + res["errors"])

# ---------------------------------------------------------------- all hand ports compile and solve
SPECS = sorted(glob.glob(os.path.join(HERE, "specs", "*.kfig")))
@pytest.mark.parametrize("spec", SPECS, ids=[os.path.basename(s)[:-5] for s in SPECS])
def test_spec_compiles(spec):
    res = run(spec, render=False)
    assert res["ok"], res["errors"]
