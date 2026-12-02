# KFig — declarative KICE math figures (Penrose backend)

```
bin/kfig check  specs/2022-sept-12-55.kfig          # validate + solve, LLM-readable errors/notes (exit 1 on error)
bin/kfig render specs/2022-sept-12-55.kfig -o renders/2022-sept-12-55 [--seed N] [--json]
python3 -m pytest -q tests                           # 107 tests (parser, constructions, solver, scene conventions, assets, diagnostics)
tools/rebuild_all.sh                                 # re-render all hand ports + comparison sheets
python3 llm/run.py ID ...                            # Opus writes specs for items (problem image + reference doc)
python3 llm/judge_all.py ID ...                      # Opus judge (order-swapped, averaged) LLM vs hand port
```

* `docs/KFIG_REFERENCE.md` — full language reference, prompt-ready (give it to an LLM as-is).
* `kfig/` — lang (parser) · model (constructions, facts, solver, DOF report) · scene (KICE conventions, 3D hidden lines,
  assets) · render (label layout, Penrose emission, roger → SVG → PNG).
* `specs/` — 25 hand ports · `renders/` — outputs (Penrose trio + SVG + PNG) · `sheets/` — comparison sheets
  (`all_*.png`: original | old declarative Penrose | KFig; `llm_*.png`: original | hand port | Opus-written).
* Pipeline: parse → exact construction of everything determined → least-squares solve of free points/params
  (incidence elimination, homotopy, multi-start, conventions as weak priors) → scene in px → label placement →
  generated Penrose Style (generic `type Fig`) → roger/MathJax SVG → PNG.

## Coverage of the KICE corpus (2021–2026 수능 + 6/9월 모의평가, 수학)

* Corpus: 241 unique figure images → 157 figures (touching pieces of one picture merged) → **156 in scope**
  (the page header 수학 영역 excluded). See `corpus/figures.json`, `corpus/excluded.json`.
* Pipeline per figure (`gen/refine.py`): Opus reads the item image + figure crop + `docs/KFIG_REFERENCE.md`, writes a
  spec; compiler errors are fed back (≤ 2 repairs); the render is judged against the crop; up to 3 revisions with the
  judge's problem list; the best candidate is kept.
* **Pass rule**: compiles AND the mean of two fresh Opus judge calls (`confirm`, `confirm2`) is ≥ 7/10, the same for
  every figure. Later rounds (`gen/v3` … `gen/v20`) re-ran only failing figures after framework fixes; the latest
  round that touched a figure decides.
* Results: `docs/COVERAGE.md` (numbers, per-figure table), `docs/coverage.json`, `docs/FAILURES.md` (failing figures
  by root cause, with history), contact sheets `sheets/coverage_XX.png` (original | KFig).
* Recompute: `python3 gen/coverage.py --sheets && python3 gen/coverage_md.py`; second judge for all figures:
  `python3 gen/rejudge.py -j 6`.
* Current: **155/156 figures pass (99.4%)**, 239/240 in-scope images; first-try compile 113/156 (72.4%).
  Sample sheet: `sheets/summary_24.png` (`python3 gen/summary_sheet.py -n 24`).
* Cost: $0 — every LLM call (`gen/calls.jsonl`) is `cc/claude-opus-5-5` via the 9router subscription route; calls
  have a 120 s read timeout and a 240 s deadline with retries (`gen/llm_timeout.py`).
