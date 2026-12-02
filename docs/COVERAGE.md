# KFig coverage of the 2021–2026 KICE math figures

**155 / 156 figures pass (99.4 %)**, covering 239 / 240 source images (99.6 %).

## What is counted

* Source: the 51 exam PDFs (수능 + 6월/9월 모의평가, 2021–2026 학년도) in `/workspace/penrose-kice/sources`, whose figure
  extraction gave **241 unique embedded images**.
* **Why 156, not 241.** A PDF image is not a figure: KICE figures are often stored as several touching image
  pieces (e.g. a curve and its labels, the two panels of R₁/R₂, a bag and a die). `corpus/build.py` merges images that
  touch on the same page, column and item into one figure → **157 figures**. One of them is the page header
  (the words 수학 영역), excluded in `corpus/excluded.json` → **156 figures in scope**. Coverage is scored per figure
  (what a student sees); the image-level number counts an image as covered when its figure passes.
* **Pass** = spec compiles AND mean of two fresh Opus judge calls (overall) >= 7/10. The judge sees the original crop and the KFig render side by side (rubric in
  `gen/judge.py`: 9–10 interchangeable, 7–8 faithful with minor cosmetic differences).
* **Process** (`gen/refine.py`): Opus writes a spec from the exam item + figure crop + `docs/KFIG_REFERENCE.md`;
  compiler errors are fed back (≤2 repairs); the render is judged; up to 3–4 revisions with the judge's problem
  list; the best candidate is kept and then judged by **two fresh** judge calls (`confirm`, `confirm2`); the
  **mean of the two** decides (≥ 7 passes). This fixed protocol is applied to every figure equally (adopted at
  checkpoint 137/156 to cancel judge noise near the threshold; it lowered that count to 125 before any re-run;
  `gen/rejudge.py` back-filled `confirm2`). Later rounds (v3…v20) re-run only failing figures after framework fixes; the latest round
  that touched a figure decides (no max over rounds).
* **LLM first-try compile rate** (fresh generation, first attempt, before any repair): 113 / 156 = 72.4 %; after compiler feedback 156 / 156 compile.
* Passing on the very first candidate (no visual revision): 86.
* **Cost: $0.** All 3565 successful LLM calls logged in `gen/calls.jsonl` (plus 25 logged errors/timeouts) went to `cc/claude-opus-5-5` through the 9router subscription route: no per-token billing. Each call has a 120 s
  read timeout and a 240 s wall-clock deadline with retries (`gen/llm_timeout.py`), so a round cannot hang.

Files: `docs/coverage.json` (per figure: images, round, candidate scores, confirm judge, spec path),
`sheets/coverage_XX.png` (original | KFig, 12 per sheet), specs under `gen/<round>/<figure>/best.kfig`.

## Passes by round

* v10: 1
* v11: 4
* v13: 2
* v14: 1
* v15: 1
* v16: 1
* v17: 1
* v18: 1
* v19: 1
* v2: 89
* v20: 2
* v3: 23
* v4: 5
* v6: 2
* v7: 6
* v8: 11
* v9: 4

## Remaining failures

| figure | score | judge's problems |
|---|---|---|
| 2024-csat-기하-p11-q28-f94 | 6.5 | Label B sits above-left of its point, where the dashed segment PH runs through it, instead of below-right as in the original. Label H overlaps the H point and the end of the dashed line. Label F′ is placed further left of its point. Part of the lower β/α edge region near the dashed C1 appears to be  |

See `docs/FAILURES.md` for the grouping by root cause.
