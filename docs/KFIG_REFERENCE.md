# KFig — reference for writing KICE-style math figures

KFig is a small declarative language for the figures of Korean CSAT / KICE mock-exam math problems
(수능·모의평가 문항 그림). You describe a figure **the way the problem text describes it**: the objects, the
given facts, and what is drawn or labelled. The compiler builds every uniquely determined object exactly,
solves the remaining unknowns from your facts (numerically), applies KICE drawing conventions, places the
labels, and renders through Penrose to SVG/PNG.

**Golden rule: translate, don't compute.** Never work out coordinates yourself. If the problem says
"∠BAC = π/3 and sin(∠BCD) = 2√7/7", write exactly that. Write a coordinate only when the problem gives one
(e.g. a focus `F = (p, 0)`, a point `(2, 0)`).

---------------------------------------------------------------------------------------------------------

## 1. File shape

One statement per line. `#` starts a comment. Blank lines are ignored.

```
# 2022 9월 12번 — 반지름 2√7인 원에 내접하는 삼각형 ABC, ∠BAC = π/3, …
w = circle(O, 2sqrt(7))        # definition (drawn, because it is top-level and drawable)
on(A, w)                       # fact (hard constraint)
polygon(A, B, C)               # drawable statement (drawn)
angle(B, A, C) = pi/3          # fact with a measure
label(angle(B, A, C), "\frac{\pi}{3}")   # annotation
hide(O)                        # annotation: O is not drawn/labelled
```

Statement kinds:

| kind | form | meaning |
|---|---|---|
| definition | `name = expr` | defines a point / object / number. Top-level drawable definitions are **drawn** |
| function | `f(x) = expr` | defines a real function (for `graph`, `between`, …) |
| parameter | `param t in (lo, hi)` · `param t in (lo, hi) ~ v` | an unknown number to be solved, strictly inside (lo, hi); `~ v` = "as drawn, t is about v" (soft) |
| fact | `on(P, c)`, `|AB| = 3`, `x(A) > 0`, … | a hard constraint |
| soft fact | `prefer <fact>` | a wish: satisfied if possible, used to pick the configuration "as in the figure" |
| drawable | `segment(A, B)`, `polygon(A, B, C) fill`, … | drawn |
| annotation | `label(…)`, `hide(…)`, `dot(…)`, `ticks(…)`, … | marks and text |
| figure | `figure [plane|space] caption="R_1" next=down …` | starts a new panel (sub-figure) |
| loop | `for k in 1..n:` + indented block | repeats statements (see §7) |

**Modifiers** go at the end of a drawable line, separated by spaces:

| modifier | effect |
|---|---|
| `dashed` / `dotted` / `solid` | line style (`solid` also stops automatic hidden-line dashing in 3D) |
| `bold` / `thick` / `thin` | stroke weight (`bold` = emphasised figure; in 3D also forces solid) |
| `fill` | light-gray fill (KICE 색칠 부분) |
| `dark` | darker gray fill (second shading level) |
| `arrow` | arrowhead at the end (vectors are arrows automatically) |
| `hidden` | defined and usable, but **not drawn** (helper objects) |
| `nolabel` | drawn but its points are not auto-labelled |

## 2. Names

* **Points are Capitalised**: `A`, `B_1`, `P1`, `O_2`, `F'`, `P_n`, `Q_{k}` (in loops). A capitalised name that
  is used but never defined is a **free point**: the solver places it to satisfy the facts.
  Every named point is labelled automatically with its name in KICE roman type (`B_1` → B₁, `F'` → F′).
  `hide(P)` removes a point's label (use it for helper points such as a circle's centre the figure does not name).
* **lowercase names are helpers** (circles, lines, numbers, functions): `w`, `c1`, `ell`, `m`, `t`, `f`.
  Helpers are never labelled automatically.
* `x`, `y` are reserved inside function bodies and `curve(…)` equations. `pi`, `e`, `inf` are constants.
* Each name has **one** definition (no reassignment). A shape constructor such as `regular(A, …, F)` or
  `cube(A, …, H)` *defines* its later vertices — do not define them again.

## 3. Numbers and expressions

* `+ - * / ^`, parentheses, implicit multiplication: `2sqrt(7)`, `3pi/4`, `a sin(b pi x)`, `2|AB|`,
  `x (x - 2)`, `t (t + 1)` (a number name followed by `(` multiplies; it is a call only for functions you defined).
* Units: `60deg` or `60°` (radians otherwise).
* Functions: `sqrt sin cos tan sec exp ln log(x) log(b, x) abs asin acos atan min max`.
* `piecewise(x <= 0: 1, x <= 1: 2 - x, else: x - 2)` — first true branch wins.
* Points/vectors: `(x, y)` or `(x, y, z)`; `A + (1, 0)`, `(A + B)/2`, `2B - A` work.
* Measures (usable anywhere a number is):

| measure | value |
|---|---|
| `|AB|`, `|O_1 D|`, `dist(P, X)` | distance (to a point, line, circle, plane) |
| `length(seg)` | length of a segment |
| `angle(B, A, C)` | the (unsigned) angle **at A**, in radians (∠BAC) |
| `x(P)`, `y(P)`, `z(P)` | coordinates (of a point — not of a number) |
| `area(A, B, C, …)`, `area(polygon(…))`, `area(region)`, `area(circle)` | area (polygons also in space) |
| `radius(c)` | radius of a circle/arc/sphere |
| `slope(line)` | slope of a line |

## 4. Constructors (exact geometry)

### Points
| call | result |
|---|---|
| `mid(A, B)` | midpoint |
| `divide(A, B, m, n)` | P on AB with AP : PB = m : n |
| `along(A, B, d)` | point at distance d from A toward B |
| `polar(C, r, t)` | C + r(cos t, sin t) |
| `rotate(P, C, t)` | P rotated about C by t (counter-clockwise; `-90deg` = clockwise) |
| `reflect(P, X)` | reflection in a point or line |
| `foot(P, X)` | foot of the perpendicular from P to a line or plane (수선의 발) |
| `center(c)` | centre of a circle/arc |
| `circumcenter(A, B, C)`, `incenter(A, B, C)`, `centroid(A, B, …)` | triangle centres |
| `meet(a, b, …)` | intersection — see below |
| `tangentpoint(P, c, which=left|right)` | point of tangency from P to circle c |
| `node(g, i, j)` | node (i, j) of a grid |

**`meet(a, b)`** intersects any two of: line, ray, segment, circle, arc, graph, implicit curve. When there are
several intersection points pick one with a selector, otherwise you get a warning:
`which=left|right|top|bottom` · `other=P` (the intersection that is not P) · `near=P` · `index=k`
(k-th from the left, 1-based) · `which=second`. Tangential contacts are found too.

### Lines, segments, polygons
| call | result |
|---|---|
| `segment(A, B)`, `line(A, B)`, `ray(A, B)`, `vector(A, B)` | as named (`line` is drawn extended a bit beyond its points, KICE style) |
| `polygon(A, B, C, …)` | closed polygon (letters in order around the boundary) |
| `perpline(l, P)` | line through P perpendicular to l |
| `parline(l, P)` | line through P parallel to l |
| `bisector(B, A, C)` | bisector ray of ∠BAC |
| `tangentline(c, P)` | tangent line to circle c at P (P on c) |

### Shapes that define their vertices (counter-clockwise lettering)
| call | defines |
|---|---|
| `regular(A, B, C, …)` | regular n-gon from the edge AB; C, D, … are defined |
| `square(A, B, C, D)` | square from AB; C, D defined |
| `rectangle(A, B, C, D[, height=h])` | rectangle on AB; C, D defined; the height is an unknown unless given or fixed by a fact |
| `cube(A, B, C, D, E, F, G, H, side=s)` | cube, top face ABCD, bottom face EFGH, **E under A**, F under B, … (space figures) |

### Circles and arcs
| call | result |
|---|---|
| `circle(O, r)` · `circle(O, A)` (through A) · `circle(A, B, C)` (through three points) | circle |
| `incircle(A, B, C)` | inscribed circle (also on a triangle in space) |
| `arc(O, A, B)` | arc of the circle centred O from A **counter-clockwise** to B |
| `semicircle(A, B)` | semicircle on diameter AB, on the left of A→B (above when A is left of B) |
| `sector(O, A, B)` | sector (부채꼴) from A counter-clockwise to B — outlined (two radii + arc); add `fill` to shade it |

### Functions, curves, regions (with axes)
| call | result |
|---|---|
| `axes(x=[a, b], y=[c, d])` | coordinate axes with origin O, arrow heads, labels x, y. `axes()` = automatic range |
| `graph(f)` · `graph(f, a, b)` | graph of a defined function (or an expression in x) on the view / on [a, b] |
| `curve(F = G)` | implicit curve, e.g. `curve(x^2/64 + y^2/16 = 1)`, `curve(y^2 = 4p x)` |
| `pcurve(t, (X(t), Y(t)[, Z(t)]), a, b)` | parametric curve |
| `between(f, g, a, b)` | region between graphs of f (top) and g (bottom) for a ≤ x ≤ b; g may be a number |
| `piece(curve, P, Q)` | the part of a graph / circle / arc from P to Q |
| `region(piece1, P, piece2, …)` | closed region bounded by pieces and points, in order |

`between(…)` and `region(…)` denote shaded areas: they are **filled by default** (no outline); `dark` for the darker gray.

Graphs are cut where they jump (no vertical join at a discontinuity). Functions are written normally:
`f(x) = a sin(b pi x)`, `g(x) = log(2, x - 1)`, `h(x) = 2^x`.

### Space figures (`figure space`)
| call | result |
|---|---|
| `solid(A, B, C, D, …)` | convex polyhedron on these vertices (tetrahedron, pyramid, prism, …) — edges drawn, hidden edges **dashed automatically** |
| `cube(…)` | see above |
| `cylinder(O1, O2, r)` with `bottom(cyl)`, `top(cyl)` | cylinder (drawn transparent; only its back rim is dashed) and its two base circles |
| `cuboid(A, B, C, D, E, F, G, H, size=(a, b, c))` | rectangular box (직육면체), lettered like `cube`; `size` optional (unknown edges otherwise) |
| `plane(A, B, C)` · `plane(circle)` | plane (for `foot`, `perpendicular`, `on`) |
| `circle(O, r, normal=(0, 0, 1))` | circle in space |
| `sphere(O, r)` · `sphere(O, A)` | sphere (구): outline; curves on its back half dashed; coordinate axes dashed where the sphere covers them; add `fill` for soft gray shading |
| `section(p, s)` · `meet(p, s)` | circle where plane p cuts sphere s (단면) |
| `crosssection(f, a, b, shape=…, at=[t1, …])` | solid whose cross-section perpendicular to the x-axis at x is a figure built on the segment from (x, 0, 0) to (x, f(x), 0) — the 입체도형 of 수능 적분 문제 |

`crosssection` shapes: `square` (정사각형, standing up), `rectangle` (with `height=` a number or a defined function name, e.g. `h(x) = 2x` then `height=h`; default half the base),
`triangle` (정삼각형), `righttriangle` (직각이등변삼각형), `semicircle` (반원). `at=[…]` draws the named sections darker.
The lines x = a and x = b across the floor are drawn automatically (`lines=false` to omit; label them with
`label(line((a, 0, 0), (a, 1, 0)), "x=a")`). Write the base curve yourself (with `pcurve(t, (t, f(t), 0), a, b)`). Upward surfaces of the solid are always shown (KICE views these solids from above).
Hidden edges are dashed by the true facing of each surface, so pick the view like the original: KICE uses a steep
receding y axis (`figure space angle=60 depth=1` or so) in which the top of the solid is seen; if your top edge comes out
dashed, increase `angle`. With `axes(…)`, the y-axis is lengthened automatically so it runs past the top of the solid (KICE).
The solid is drawn translucent: floor lines (x = a, x = b) and the base curve stay **visible through it**, as in
KICE. Only surfaces facing clearly upward (a square's top) are always shown; slanted faces (a triangle's back face)
follow their true facing, so the hidden edge behind them is dashed.
KICE draws these solids **not to scale** (the x direction stretched, heights squashed); match the original's
proportions with `xscale=` / `zscale=` on the `figure space` line (e.g. `figure space angle=50 depth=0.45 xscale=1.5 zscale=0.6`)
instead of changing the function.

**Drawing size.** Every figure is normalised to about 300 px across, with 16 px letters. KICE draws large, busy
figures bigger relative to their letters, e.g. two big circles with a small quadrilateral and fraction-valued
angles between them. If labels are crowded into narrow gaps that the original's labels fit into easily, enlarge the
drawing with `size=` on the `figure` line (`figure size=400`, or `figure space size=380 …`); the letters stay the same size.
Angle values in a tight angle shrink their arc automatically so the value fits between the arc and the next line.

**Projection.** Space panels use the KICE oblique projection by default (x to the right, y receding at
`angle=40` degrees with scale `depth=0.5`, z up). Options on the `figure space …` line:
`angle=`, `depth=`, `xangle=` (tilt the x axis by this many degrees, for "turned" boxes), or
`view=orth azim=-25 elev=20` (orthographic camera: azimuth and elevation in degrees — use for spheres, cones,
and solids the original draws "photographically").
`view=coord` is the usual KICE 좌표공간 picture: **x toward the viewer (drawn to the lower left), y to the right, z up**
(`angle=`, `depth=` tune the x direction). `xscale=`, `yscale=`, `zscale=` (any view) stretch one axis on the page
for schematic pictures (not with spheres, which must stay round). Use it whenever the original shows coordinate axes like that. Choose the one that looks like the original.

**Intersecting planes.** Draw each plane as a big `polygon(…) sheet`: a sheet is opaque, so every curve, segment
and plane edge that lies behind it (as seen by the viewer) is dashed automatically — the KICE picture of two planes
α, β meeting along a line, with the circle/ellipse halves behind the other plane dashed. Curves lying in a sheet's
own plane are never hidden by that sheet. Point letters written plainly in `label(A, "A")` are set roman.
**Orientation of two planes (이면각 figures).** KICE puts the planes' common line almost **horizontal on the page,
rising gently to the right**. The lower plane β lies flat, drawn as a wide parallelogram. The tilted plane α rises
steeply up and to the right above the line and continues below it toward the lower left. To get this, put the common
line along the x axis (`A = (-9, 0, 0)`, `B = (9, 0, 0)`). Let β be the plane z = 0. α makes the dihedral angle θ
with β: it contains the x axis and the direction (0, cos θ, sin θ). Use the default oblique view, or
`angle=30 depth=0.6`. A point's foot on β (`H = foot(P, beta)`) then sits **directly below** P on the page, as it
does in KICE. Check that other points (B, Q …) are not hidden on segment PH; if one is, change the free parameter
that places it, not the view.

Segments/polygons that pass behind faces of a `solid`/`cube` are dashed automatically. `bold` cut-figures and
anything marked `solid` stay solid (KICE draws emphasised sections solid).

### Assets (illustrations)
| call | draws |
|---|---|
| `grid(nx, ny)` | road network of nx × ny unit blocks (도로망); use `node(g, i, j)` for points |
| `roundtable(n[, seats=white])` | round table with n seats (원형 탁자); seats gray by default, `seats=white` for outlined seats |
| `bag(white=[1, 2, 3], black=[4, 5])` | pouch (주머니) with numbered balls (scattered) ; `white=3` (a count) = unnumbered; also `gray=`, `cards=[…]` (numbered cards standing in rows of up to 5); `rows=[3, 2]` sets how many items stand in each row, top to bottom |
| `balls(white=[…], black=[…][, cluster=true])` | balls without a pouch (in a row, or a heap) |
| `cards(["1", "2", "A", …][, tilt=true, shape=square, captions=[…], arrows=true, double=true, shadow=true])` | number/letter cards (카드) in a row (portrait by default); `tilt` = scattered zig-zag with shadows, `captions` = text under each, `arrows` = arrows from caption to card; `shape=tall` (taller than portrait), `corner=sharp` (square corners), `pattern="wave"` (the band of wave arcs KICE prints along the bottom of a card) — e.g. `cards(["1", "2", "3"], shape="tall", corner="sharp", pattern="wave", captions=[…], arrows=true)` |
| `dice()` · `dice(top=1, left=2, right=3)` | a die (주사위) drawn isometrically; the numbers of pips on the three visible faces |
| `coins(["앞면", "뒷면", …][, captions=[…], year=2025])` | 500-won coins (동전): 앞면 = crane + 오백원, 뒷면 = year, 500, 한국은행; `captions` = text under each with an arrow |
| `chairs(["3", "2", "", "", "1", "6"])` | folding chairs set out on a circle facing its centre (원형 의자), numbers counter-clockwise from the top-left seat; `""` = number not visible; chairs at the front show their backs; drawn as steel folding chairs (tube frame with crossing legs, rounded backrest, thick seat) |
| `boxes(["A", "B"][, white=[6, 0], black=[7, 0], gray=[…], pile=17, depth=2])` | long open-top boxes (상자) labelled on the front; `white=`/`black=`/`gray=` give the number of balls lying in each box; `pile=n` = a loose heap of n balls (with gaps, staggered rows) beside them; inside each box the back corner edge and the floor's back edge show through the opening; `depth=1.5` gives the usual long KICE box |
| `flipcard("A", "B")` | one card shown front and back (앞면/뒷면) |

Every asset takes `caption="…"` (text under it, e.g. `caption="[주머니 A]"`). Several assets on consecutive lines are
laid out left to right. Text may be Hangul anywhere (labels, captions, `text`): plain Hangul is typeset in a
Korean serif (명조) font like the exam, TeX elsewhere. Assets are illustrations: they need no points, axes or facts.

## 5. Facts

Facts are hard constraints unless prefixed with `prefer`. Equalities/inequalities between numbers are facts:
`|AB| = 5`, `|AD| = |BC|`, `angle(B, A, C) = pi/3`, `sin(angle(B, C, D)) = 2sqrt(7)/7`, `area(A, B, C) = 6`,
`x(A) > 0`, `|BC| < |AD|`, `y(P) != 0`. Strict inequalities are satisfied with a visible margin.

| fact | meaning |
|---|---|
| `on(P, X)` | P lies on a circle, arc, line, segment, ray, graph, curve or plane |
| `perpendicular(l, m)` | lines/segments/planes perpendicular (line ⟂ plane too) |
| `parallel(l, m)` | parallel |
| `horizontal(A, B)` | AB horizontal, B to the right of A |
| `vertical(A, B)` | AB vertical, B above A |
| `collinear(A, B, C)` | on one line |
| `between(P, A, B)` | P on segment AB, strictly between |
| `touches(a, b)` | tangent (line–circle, circle–circle, circle–sphere, line–graph, line–implicit curve, circle–curve) |
| `above(P, l)` / `below(P, l)` | P above/below a line (or a number: `above(P, 2)` means y > 2) |
| `leftof(P, l)` / `rightof(P, l)` | likewise |
| `ccw(A, B, C)` / `cw(A, B, C)` | orientation of the triangle |
| `opposite(P, Q, l)` / `sameside(P, Q, l)` | on opposite / the same side of a line |
| `inside(P, X)` / `outside(P, X)` | relative to a circle, sphere or polygon |
| `ground(A, B, C, …)` | points lie on the floor z = 0 (space) |
| `equal(a, b)` | same as `a = b` |
| `concyclic(A, B, C, D)` | on one circle |
| `distinct(A, B, …)` | pairwise different |

**Unknown numbers.** If the problem's figure depends on a number it does not state directly (a, b, m, the
height h, …), declare `param a in (lo, hi)` and state the problem's own conditions about it
(e.g. `area(O, A, B) = 5`, `slope(line(O, A)) * slope(line(O, B)) = 5/4`). The solver finds it.
The interval only has to be roughly right.

**Depicted values.** A KICE figure is one representative case. When the problem leaves a number free but the
picture clearly shows a particular shape (a point roughly at x ≈ 2, a slope ≈ 1), say so with `~`:
`param a in (0, 5) ~ 2`. This is a soft wish like `prefer`; it never overrides facts. Use it (or `prefer`
equalities such as `prefer |AB| = |BC|`) to match the proportions of the original instead of leaving them to
chance.

## 6. Conventions (what you get without writing anything)

* **Pose**: unless you state `horizontal`/`vertical`/`ground` or use axes, the figure is turned so that the
  base edge of the first polygon (its 2nd → 3rd vertex, e.g. BC of `polygon(A, B, C)`) is horizontal at the
  bottom, and lettering runs counter-clockwise. A figure without polygons uses its first segment.
* **Shape**: polygons are kept convex, angles not slivers, distinct points apart. Scale is free (the figure is
  normalised); only ratios/given lengths matter.
* **Mirror/rotation ambiguity**: if the facts allow several configurations, the conventional one is chosen. If the
  original figure clearly shows another, steer it with `prefer` facts, e.g. `prefer x(A) < x(B)`,
  `prefer above(D, line(B, C))`, `prefer y(D) > 1`. If it *must* hold, write it as a hard fact
  (`opposite(D, A, line(B, C))`).
* **Under-determined figures** are fine (most KICE figures are "one representative case"): the compiler prints
  a `note: under-determined — …` and picks a representative. Add facts only if the note names something the
  problem actually fixes.
* **Labels** are placed automatically, away from lines, curves and other labels; point labels go in the
  emptiest direction. You only write the text. Use `dir=left|right|top|bottom` only if the original clearly
  puts it elsewhere.
* **Lines** (`line`) are drawn a little beyond their outermost points, like KICE; with axes they are clipped
  to the view.
* **Space**: oblique projection (receding axis at 40°, depth 0.5), hidden edges of solids dashed.

### Spheres together (automatic)

* A great circle of a drawn sphere (its equator, `circle(O, r, normal=…)` with the sphere's centre and radius) is drawn
  with a thin line, dashed behind the sphere, as KICE does; `bold`/`thick` override.
* Check left/right: KICE figures are not symmetric — which vertex sits on the sphere's outline, which edge slopes which
  way. If the result is the mirror image of the original (left and right swapped), add the flag **`mirror`** to the
  `figure` line (`figure space view=orth elev=14 azim=-90 mirror`): the finished drawing is flipped left-right on the
  page, with the same hidden lines and labels. This is the simplest fix; you can also change the free angle/parameter
  (or `azim`). `mirror` works in plane and space figures without coordinate axes; with `axes(…)` it is ignored.
* A sphere is always drawn as a **circle**, also in the oblique default view (KICE never draws a sphere as an ellipse).
* `perpendicular(plane(A, B, H), plane(B, C, D))` / `parallel(plane, plane)` compare the two planes' normals.

* When two or more spheres are drawn, the part of each sphere's outline that lies **inside another sphere** is
  drawn thin and dashed; the rest stays solid (the KICE picture of a union of balls). Write nothing extra.
* A point named `O` (or any labelled point) at the origin of a space figure with `axes` takes over the axes' `O`
  label, so `O` is never printed twice; it goes lower-left of the origin like the 2D convention.

## 7. Panels and loops (sequence figures R₁, R₂, …)

```
figure caption="R_1"
…statements of the first picture…

figure caption="R_2" next=down        # next=down stacks below instead of to the right
…statements…
```

Each `figure` is solved independently (repeat the shared facts). Options: `plane` (default) / `space`,
`caption="…"` (TeX), `caption_at=bottom|left|top` (KICE sequence figures usually put R₁, R₂ … at the left: `caption_at=left`),
`next=down`, `etc=true` (on the last panel: the ⋮ marks KICE puts under a sequence that continues), and for space figures `view=coord`, `view=orth azim= elev=`, `xangle=`, and `angle=` (degrees of the receding axis; `90` =
front view from slightly above, good for cylinders) and `depth=` (receding scale).

Loops repeat a block; `{k}` and `{k+1}` are substituted inside names, and `k` is a number in expressions:

```
for k in 1..2:
    O_{k+1} = rotate(A_{k}, O_{k}, 5pi/12)
    sector(O_{k}, A_{k}, B_{k}) fill
    polygon((k pi/6, 0, 0), (k pi/6, 1, 0), (k pi/6, 1, 1))
```

## 8. Annotations

| call | effect |
|---|---|
| `label(P, "\mathrm{P}_{n+1}")` | replace a point's automatic label |
| `label(seg, "3")`, `label(segment(A, B), "a")` | label beside a segment (outside the figure) |
| `label(curve_or_circle_or_line, "y=2^x")` | label next to a graph/curve/circle/line |
| `label(region_or_polygon, "f(\theta)")` | label inside a region |
| `label(angle(B, A, C), "\theta")` | angle arc at A plus label — if `angle(B, A, C)` is also written, the two merge into one arc (modifiers such as `double` are kept) |
| `label(P, "…", dir=left)` | force the side: `left right top bottom topleft topright bottomleft bottomright` (for points, curves and lines) |
| `label(curve_or_circle, "C", dir=bottomright) leader` | KICE pointer label: the name sits off the curve in direction `dir` with a small curved arrow pointing at the curve (use it when the original labels a section circle, ellipse or region with an arrow) |
| `angle(B, A, C)` (as a statement) | angle arc only; add `double` / `triple` for two/three arcs (KICE marks equal angles with the same number of arcs) |
| `rightangle(A, H, B)` | right-angle mark at H |
| `ticks(segment(A, M), segment(M, B), n=2)` | equal-length tick marks (n strokes) |
| `dimension(A, B, "4")` | KICE length mark: thin dashed arc from A to B bulging away from the figure, the length written on it (`side=in`, `side=up|down|left|right`, `bulge=0.16`; a horizontal mark on a segment that is not a polygon side, e.g. a radius, bulges upward by default) — use it when the original shows such dashed arcs instead of a label beside the side |
| `dot(P, (1, 2), …)` / `hollow(…)` | filled / open dot (graph endpoints) |
| `guide(P[, x|y])` | dashed guide line(s) from P to the axes |
| `xtick(v[, "tex"])` / `ytick(v[, "tex"])` | axis tick label, e.g. `xtick(a, "a_n")` |
| `text(P, "tex")` | free text at a point |
| `hide(P, Q, …)` | no label for these points |

Labels are TeX (MathJax): `"\frac{\pi}{3}"`, `"y=\log_2 (x-1)"`, `"C_1"`, `"\theta"`. Point letters are
roman automatically; write `\mathrm{P}` yourself only in custom point labels. Write single backslashes.

## 9. Diagnostics (read them and fix the spec)

* `error: line N: …` + `hint:` — syntax, unknown name, wrong arguments, impossible construction. Fix that line.
* `error: these facts cannot all hold: line N: <fact> …` — contradictory or impossible facts (or a param interval
  that excludes the solution). Re-read the problem; widen a `param` range; check a mis-read number.
* `warning: a meet(...) has several intersection points …` — add a selector.
* `note: under-determined — P, Q can still move` — usually fine (representative figure).

## 10. Translation recipe (problem text → spec)

1. Decide the panel: plane / `axes(…)` (any coordinate or graph) / `space`.
2. Write the objects in the order the text introduces them, one line each, with the **same letters**.
   "원 C 위의 점 A" → `on(A, c)`; "선분 AB의 중점 M" → `M = mid(A, B)`; "점 P에서 직선 l에 내린 수선의 발 H"
   → `H = foot(P, l)`; "두 곡선의 교점" → `meet(…)` with a selector.
3. Write every given number as a fact (`|AB| = 2`, `angle(…) = …`, `area(…) = …`), unknown constants as `param`.
4. Draw exactly what the original figure draws (segments, polygons, `fill` for 색칠, `dashed` for dotted lines that
   are not hidden edges). Use `hidden` for helpers that are not drawn.
5. Labels: points are automatic; add `label(…)` for angles θ, curve equations, region names, lengths shown in
   the figure. `hide(…)` unnamed helper points.
6. If the original's arrangement differs (mirror, which side), add `prefer …` facts.
7. Run `kfig check spec.kfig`; fix errors from the messages; then `kfig render spec.kfig -o renders/x`.

## 11. Worked examples

### Plane geometry with angle and trigonometric conditions
```
# 반지름 2√7인 원에 내접하는 삼각형 ABC, ∠BAC = π/3, 원 위의 점 D (sin∠BCD = 2√7/7), A와 D는 BC의 반대쪽
w = circle(O, 2sqrt(7))
on(A, w)
on(B, w)
on(C, w)
on(D, w)
polygon(A, B, C)
segment(B, D)
segment(C, D)
angle(B, A, C) = pi/3
sin(angle(B, C, D)) = 2sqrt(7)/7
opposite(D, A, line(B, C))
label(angle(B, A, C), "\frac{\pi}{3}")
hide(O)
```

### Semicircle, parameter angle, shaded regions
```
horizontal(A, B)
|AB| = 2
O = mid(A, B)
semicircle(A, B)
segment(A, B)
on(P, semicircle(A, B))
param t in (0.25, pi/4)
angle(O, A, P) = t
m = perpline(line(A, B), B) hidden
Q = meet(line(O, P), m)
R = meet(bisector(O, Q, B), line(A, P))
s = meet(line(A, P), m)
segment(A, s)
segment(B, Q)
segment(O, Q)
segment(Q, R)
polygon(O, A, P) fill
polygon(P, Q, R) fill
label(polygon(O, A, P), "f(\theta)")
label(polygon(P, Q, R), "g(\theta)")
label(angle(O, A, P), "\theta")
rightangle(A, B, Q)
```

### Graphs with unknown coefficients solved from the problem's conditions
```
param a in (0.5, 5)
param b in (0.1, 2)
axes()
f(x) = a sin(b pi x)
graph(f, 0, 3/b)
g(x) = a
graph(g, 0, 3.4/b)
O = (0, 0)
A = meet(graph(f, 0, 3/b), graph(g), index=1)
B = meet(graph(f, 0, 3/b), graph(g), index=2)
area(O, A, B) = 5
slope(line(O, A)) * slope(line(O, B)) = 5/4
polygon(O, A, B) fill
label(graph(f, 0, 3/b), "y=a\sin b\pi x")
label(graph(g), "y=a")
```

### Areas between curves
```
param m in (-5, -1)
axes(x=[-1.6, 3.0], y=[-1.4, 4.4])
f(x) = x^3/4 + x/2
l(x) = m x + 2
graph(f)
graph(l)
line((2, 0), (2, 1))
P = meet(graph(f), graph(l))
hide(P)
rA = between(l, f, 0, x(P))
rB = between(f, l, x(P), 2)
area(rB) - area(rA) = 2/3
label(rA, "A")
label(rB, "B")
label(graph(f), "y=\frac{1}{4}x^3+\frac{1}{2}x")
label(graph(l), "y=mx+2")
label(line((2, 0), (2, 1)), "x=2")
```

### Piecewise function with open/closed endpoints
```
axes(x=[-2.8, 2.8], y=[-1.8, 2.8])
f(x) = piecewise(x <= 0: 1, x <= 1: 2 - x, else: x - 2)
graph(f, -2, 2)
dot((-2, 1), (0, 1), (1, 1), (2, 0))
hollow((0, 2), (1, -1))
guide((-2, 1), x)
guide((1, 1))
guide((1, -1))
xtick(-2)
xtick(1)
xtick(2)
ytick(1)
ytick(2)
ytick(-1)
label(graph(f, -2, 2), "y=f(x)")
```

### Conics with tangency and an area condition
```
axes()
E = curve(x^2/64 + y^2/16 = 1)
F = (sqrt(48), 0)
F' = (-sqrt(48), 0)
on(A, E)
x(A) > 0
y(A) > 0
param b in (-40, 0)
param r in (0.1, 40)
B = (0, b)
c = circle(B, r)
touches(line(A, F), c)
touches(line(A, F'), c)
area(A, F, B, F') = 72
line(A, F)
line(A, F')
segment(B, F)
segment(B, F')
label(E, "\frac{x^2}{64}+\frac{y^2}{16}=1")
label(c, "C")
```

### Sequence figure with panels and a loop
```
figure caption="R_1"
rectangle(A, B_1, C_1, D_1)
vertical(B_1, A)
|AB_1| = 2
|AD_1| = 4
E_1 = divide(A, D_1, 3, 1)
F_1 = rotate(C_1, mid(E_1, C_1), -90deg)
polygon(E_1, F_1, C_1, D_1) fill
segment(E_1, C_1)

figure caption="R_2" next=down
rectangle(A, B_1, C_1, D_1)
vertical(B_1, A)
|AB_1| = 2
|AD_1| = 4
for k in 1..2:
    E_{k} = divide(A, D_{k}, 3, 1)
    F_{k} = rotate(C_{k}, mid(E_{k}, C_{k}), -90deg)
    polygon(E_{k}, F_{k}, C_{k}, D_{k}) fill
    segment(E_{k}, C_{k})
rectangle(A, B_2, C_2, D_2)
on(B_2, segment(A, B_1))
on(C_2, segment(E_1, F_1))
|AD_2| = 2|AB_2|
```

### Space: cube, tetrahedron, cylinder
```
figure space
cube(A, B, C, D, E, F, G, H, side=4)
M = mid(A, D)
polygon(M, E, G) bold
```
```
figure space
solid(A, B, C, D)
M = mid(B, C)
|AB| = 6
|BC| = 4sqrt(5)
|AM| = |MD|
|AM| = |AD|
perpendicular(line(B, C), plane(A, M, D))
ground(B, C, D)
horizontal(B, D)
y(C) < y(B)
z(A) > 0
segment(A, M)
segment(M, D)
incircle(A, C, D) fill
```
```
figure space angle=90 depth=0.35
param h in (2, 12)
cyl = cylinder((0, 0, 0), (0, 0, h), 5/2)
c1 = bottom(cyl) hidden
c2 = top(cyl) hidden
on(A, c1)
on(B, c1)
on(C, c2)
on(D, c2)
|AB| = 5
|CD| = 3
parallel(line(A, B), line(C, D))
H = foot(D, plane(c1))
area(polygon(A, B, C, D)) = 4 area(polygon(A, B, H))
polygon(A, B, C, D)
segment(A, H)
segment(H, B)
segment(D, H) dashed
prefer x(A) < -1.5
prefer y(D) > 1
label(c1, "C_1", dir=bottom)
label(c2, "C_2", dir=left)
```

### Illustrations
```
g = grid(4, 2)
A = node(g, 0, 0)
B = node(g, 4, 2)
P = node(g, 3, 1)
dot(A, B, P)
```
```
bag(white=[1, 2, 3, 4, 5], black=[2, 3, 4, 5, 6])
```
```
roundtable(5)
```

## 12. Common mistakes

* Computing coordinates by hand (`A = (1.73, 2.0)`): state the facts instead.
* Lowercase point names (`p`) — points must be Capitalised.
* Defining a vertex that a shape constructor already defines (`regular(A..F)` then `C = …`).
* `meet` without a selector when two intersections exist.
* Double backslashes in labels (`"\\frac"`) — write `"\frac"`.
* Writing `angle(A, B, C)` for ∠BAC — the **middle** argument is the vertex.
* Forgetting `hidden` on construction helpers that the figure does not show.
* Drawing a hidden edge of a solid with `dashed` by hand — it is automatic (only add `dashed` for edges the
  original dashes for other reasons, e.g. a perpendicular inside a cylinder).
* `line(A, B)` where the original draws only the segment AB (or a ray): use `segment` / `ray`; `line` is for
  lines that visibly run past their points.
* `x(t)` for a number t — `x(…)` is the x-coordinate of a **point**.

## 13. Fidelity checklist (making it look like the original)

The goal is a figure a student could not tell apart from the exam's. Before finishing, compare with the
original picture:

1. **View**: with axes, set `axes(x=[a, b], y=[c, d])` to the range the original shows (where its arrows
   end), so the aspect ratio and the curve's extent match. Cut graphs where the original cuts them
   (`graph(f, a, b)`).
1b. **Angle values**: write them with `label(angle(B, A, C), "\frac{2}{3}\pi")` (arc + label placed clear of the
   sides), never with `text(...)` at a guessed offset — guessed offsets collide with the sides.
   In space figures also run the axes the full length the original shows (e.g. the y-axis of a 부피 figure
   usually runs past the solid: `axes(y=[-0.6, 1.2·(largest y)])` or more).
2. **Proportions**: if a point/number is free, pin the drawn case with `param … ~ v` or `prefer` facts
   (`prefer |AB| = |AC|`, `prefer x(P) > 2`). Mirror images count as different: steer them with `prefer`.
3. **What is drawn**: draw exactly the original's lines — no extra helper lines (`hidden`), no missing
   dashed guides (`guide(P)`, `segment(…) dashed`), segments vs lines, shaded parts (`fill`, `dark`).
4. **Labels**: every label the original shows, with the same text (`label(…)`, `xtick`, `ytick`, `hide` for
   unlabelled points). Only use `dir=` when the original clearly puts a label on another side.
5. **Illustrations**: use an asset (bag, cards, dice, coins, chairs, boxes, roundtable, grid) rather than
   drawing them with polygons.
6. **3D**: pick the projection that resembles the original (`angle`, `depth`, `xangle` or `view=orth`).

## 14. More examples

**Pouch and cards (확률 문항 삽화)**
```
bag(white=[1, 2, 3], black=[4, 5], caption="[주머니 A]")
bag(white=2, black=3, caption="[주머니 B]")
```
```
cards(["1", "2", "3", "4", "5", "6"], captions=["첫 번째", "두 번째", "세 번째", "네 번째", "다섯 번째", "여섯 번째"])
```

**Solid with square cross-sections (적분 입체도형)**
```
figure space angle=55 depth=0.9
axes(x=[-0.5, 3], y=[-0.4, 3])
f(x) = sqrt(x) + 1
crosssection(f, 1, 2, shape="square")
pcurve(t, (t, f(t), 0), 0.2, 2.8)
label(line((1, 0, 0), (1, 1, 0)), "x=1")
label(line((2, 0, 0), (2, 1, 0)), "x=2")
```

**Sphere and a plane section (구와 평면)**
```
figure space view=orth elev=18 azim=-30
O = (0, 0, 0)
s = sphere(O, 3)
p = plane((0, 0, 1), (1, 0, 1), (0, 1, 1))
c = section(p, s)
on(P, c)
segment(O, P)
hide(O)
```

**Sequence figure with left captions**
```
figure caption="R_1" caption_at=left
square(A, B, C, D)
sector(A, B, D) fill
figure caption="R_2" caption_at=left
square(A, B, C, D)
…
```

