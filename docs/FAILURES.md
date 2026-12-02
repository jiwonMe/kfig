# Failing figures by root cause

## Snapshot 2026-12-02 08:40 KST — 155/156 pass (2-judge mean), 1 failing — target 99 % reached (99.4 %)

| group | figures | remaining cause | next framework step |
|---|---|---|---|
| B labels (crowded 3D) | f94 (6.5; was 5.0) | the geometry now matches (common line horizontal, H below P), but the labels B and H sit in a spot where five curves/lines cross, and every candidate position hits a line; the judge wants B lower-right, H clear of PH | a global label optimiser (move several labels jointly / allow leader-free longer offsets) |

Fixed in v20, with framework changes only:
* f63 (9.0): new `mirror` flag on the `figure` line; the generator used it at once.
* f106 (9.0): fraction label widths had been overestimated about 2× (`\pi` counted as 3 glyphs), so labels never fit inside narrow angles. Arcs of labelled tight angles now shrink. `figure size=` is documented for big, busy figures. `angle()` and `label(angle())` merge into one arc.
* f94 (5.0 → 6.5): orientation guidance for two-plane figures.

## Snapshot 2026-12-02 08:24 KST — 153/156 pass (2-judge mean), 3 failing

| group | figures | remaining cause | next framework step |
|---|---|---|---|
| B labels | f106 (6.0) | KICE sets the fraction labels 2/3π, 3/4π tight inside narrow angles; at our label size a fraction is wider than the gap between the vertex and BD, so any placement touches BD | fraction labels at KICE's smaller relative size (\tfrac-like) or a placement pass that may shrink the arc; `angle(…)` + `label(angle(…))` now merge into one arc (was drawn twice) |
| C planes | f94 (5.0) | B falls on segment PH, C1 too narrow — the solver's branch/proportion choice for the two-plane configuration | priors for plane-angle proportions in two-plane figures |
| F solid with sphere | f63 (6.0) | mirrored left/right configuration; renders take about 120 s each, and round v18 hung on API calls (killed 08:24 KST, partial candidates kept) | orientation priors ("which side is the silhouette vertex on") |

Fixed since 07:43: f89, f96, f142 (v18), f134 (v19: hidden cap arcs, y-axis past the solid).

## Snapshot 2026-12-02 07:43 KST — 149/156 pass (2-judge mean), 7 failing

| group | figures | remaining cause | next framework step |
|---|---|---|---|
| D cross-section solids | f89, f134, f142 | f89: top edges should curve (generator picks a function/view that flattens them); f134: y-axis range cut short by the spec, missing short dashed arc where the small end cap passes behind the tube; f142: the judge reads the curve label differently (√x + x ln x vs √(x + x ln x)) — check the item text | hidden part of an end-cap arc behind the tube; axis-range guidance for 부피 figures |
| C planes | f94 | B falls on segment PH and C1 proportions | sheet planes are in; positions are solver/branch choices |
| A art | f96 | ball count 9 vs 8 (the generator's choice), balls rising above the box rim | clip balls to the box opening |
| B labels | f106 | angle labels written with `text` crowd BD; angle arcs larger than KICE | smaller default angle arcs; prompt to use `label(angle(…))` |
| F solid with sphere | f63 | mirrored left/right configuration | orientation priors |

Fixed since 07:15: f108 (union-of-spheres dashing + leader), f138 (plane⊥plane fact was wrongly satisfied by parallel
planes → now compiles; spheres round in oblique), f155, f42/f66/f126/f141 (chair, card, box assets), f67, f78.

## Snapshot 2026-12-02 07:15 KST — 140/156 pass (2-judge mean protocol), 16 failing

Protocol change: a figure now passes when the **mean of two fresh judge calls** is ≥ 7, for every figure
(`gen/rejudge.py` back-filled the second call). That moved the 137/156 checkpoint to 125/156 before any re-run;
rounds v8 and v9 re-ran only the failing figures and brought it to 140.

| group | root cause | figures | framework status |
|---|---|---|---|
| D cross-section solids | the original is schematic, not to scale; floor lines; facing of the top edges | f67, f89, f134, f142 | added `xscale/zscale`, floor lines hidden behind the solid, auto `x=a/b` lines; the LLM does not yet use the stretch reliably |
| C 3D orientation / planes | orientation chosen differently; hidden halves behind planes | f94, f108, f155 | added `view=coord`, `polygon … sheet` (opaque planes, after v9 started, so not re-run yet), dashed inner outlines of sphere unions, `leader` labels |
| A art | chairs, cards, boxes, balls still judged crude | f42, f66, f96, f126, f141 | asset upgrades needed (folding chairs, inner edges of open boxes, tall sharp cards) |
| B labels | label positions/italics | f78, f106 | plain point letters now set roman (after v9 started) |
| F no judged render | f63, f138: the generator does not finish a compiled render inside its budget | f63, f138 | still running in v8 |

## Snapshot 2026-12-02 07:05 KST — 137/156 pass, 19 failing
(`python3 gen/coverage.py`, latest round per figure decides; pass = compiles AND fresh Opus judge >= 7)

| group | root cause | level | figures |
|---|---|---|---|
| D (5) | cross-section solids (미적분 26): with the LLM's projection the top face is back-facing, so the top edge is dashed/kinked; x=a/x=b lines too short; semicircle chords | framework (xsec drawing/view defaults) | f67, f89, f134, f142 (+ f121 passed) |
| C (6) | 3D configuration: planes/spheres/axes/box oriented differently from the original; hidden parts of spheres not dashed (f108); duplicate O (f131) | projection vocabulary + LLM spec | f94, f108, f131, f154, f155 |
| A (4) | illustration art still judged crude: folding chairs (f42, f126), crane on the coin (f127), box/bag relative size (f96) | framework (assets) | f42, f96, f126, f127 |
| B (3) | labels: curve label over a vertical line (f58), `x = 2` beside a *segment* (foot rule only covers `line`) (f135), arc/angle labels (f106) | framework (layout) | f58, f106, f135 |
| E (1) | sequence figure: ⋮ marks and C₁/C₂ label sides | framework / spec | f78 |
| F (2) | no judged render yet (v6 round still running at snapshot) | pipeline | f63, f138 |

## Snapshot 06:35 KST — 125/156 pass, 31 failing
Groups then: A assets 8, B labels 8, C 3D 6, D xsec 5, E panels 2, F 2. Fixed since: A re-run with the new chairs/boxes/
coins/ball piles (+4), B `x=k` labels at the line's foot under the x-axis (+5), E common panel scale (+0, now only ⋮).
