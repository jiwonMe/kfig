# KFig — declarative KICE math figures

KFig is a small language (`.kfig`) for drawing Korean CSAT / KICE (수능·평가원) math figures. The **Python** package in `kfig/` remains the reference implementation (Penrose backend). The **Rust** crate in `kfig-rs/` parses and solves the same language, renders **SVG in-process**, and compiles to **WebAssembly** for the browser playground.

**Live playground:** [https://jiwonme.github.io/kfig/](https://jiwonme.github.io/kfig/) (GitHub Pages; enable *Source: GitHub Actions* in repo Settings → Pages if deploy has not run yet).

## Quick start (Python — reference)

```
bin/kfig check  specs/2022-sept-12-55.kfig          # validate + solve, LLM-readable errors/notes (exit 1 on error)
bin/kfig render specs/2022-sept-12-55.kfig -o renders/2022-sept-12-55 [--seed N] [--json]
python3 -m pytest -q tests                           # parser, constructions, solver, scene, assets
tools/rebuild_all.sh                                 # re-render hand ports + comparison sheets
```

* `docs/KFIG_REFERENCE.md` — full language reference (prompt-ready for LLMs).
* `kfig/` — parser · model (solver) · scene · render (Penrose → roger → SVG/PNG).
* `specs/` — 25 hand ports · `examples/` — additional samples with expected PNGs.

## Rust / WebAssembly architecture

```
.kfig text
  → kfig-core: parse_program → Panel::compile → Panel::solve (multi-start LM)
  → scene: KICE conventions, 3D hidden lines, labels
  → render: SVG + data-katex attributes (KaTeX in the browser)
```

| Crate | Role |
|-------|------|
| `kfig-rs/kfig-core` | Library + `kfig-solve` CLI (`cargo run -p kfig-core --bin kfig-solve -- spec.kfig`) |
| `kfig-rs/kfig-wasm` | `wasm-bindgen` export `render(source) -> JSON { ok, svg \| error }` |
| `playground/` | React + Vite playground — **default: Python (Pyodide) + `@penrose/core`**; optional Rust WASM fallback; ⌘K 예제 검색 |

**Parity:** see `docs/RUST_PARITY.md` for specs that do not yet match Python solve/render 1:1.

### Build locally

Requirements: Rust stable, `wasm-pack` for the playground.

```bash
# Rust tests (solver subset + compile-all; full 25-spec solve is `#[ignore]`)
cargo test -p kfig-core

# WASM + copy into playground/
bash tools/build-wasm.sh

# Playground dev server (Python+Penrose default; wasm/ optional for Rust fallback)
cd playground && npm install && npm run dev
# 156-figure browser parity vs corpus python.png:
cd playground && npm run build && npm run parity
# open http://localhost:5173/kfig/

# Production-like preview under /kfig/
cd playground && npm run build && npm run preview
```

CI (`.github/workflows/pages.yml`): on push to `main`, builds WASM, runs `npm run build` in `playground/`, deploys `dist/` plus `specs/`, `examples/`, thumbnails to GitHub Pages.

## Layout

* `docs/KFIG_REFERENCE.md` — language spec.
* `kfig/` — Python reference.
* `kfig-rs/` — Rust parser, geometry, solver, scene, SVG render, WASM.
* `playground/` — browser UI.
* `specs/`, `examples/` — corpus specs; `sheets/` — comparison PNGs; `corpus/crops/` — exam crops.

## Python render pipeline (unchanged)

Parse → exact construction → least-squares solve (incidence elimination, homotopy, multi-start) → scene → Penrose trio → roger/MathJax SVG → PNG.

## Coverage of the KICE corpus (2021–2026 수능 + 6/9월 모의평가, 수학)

* Corpus: 241 unique figure images → **156 in scope**. See `corpus/figures.json`, `docs/COVERAGE.md`.
* Python pipeline current: **155/156 figures pass (99.4%)**.
* Sample sheet: `sheets/summary_24.png`.