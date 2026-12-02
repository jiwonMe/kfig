# Rust KFig — 156-figure corpus coverage

Python reference on this corpus: **155/156** pass (`corpus/figures/index.json`; the lone Python fail is `2024-csat-기하-p11-q28-f94`).

Rust progress is tracked with `kfig-coverage` (parse → solve → SVG → rasterize → compare to `python.png`).

## Pass criteria

| Stage | Criterion |
|-------|-----------|
| **Parse** | `build(spec)` succeeds |
| **Solve** | `panel.solve(30, seed)` finishes; hard residual budget same as `kfig-solve` |
| **Render** | `render_source` produces SVG |
| **Visual (auto)** | Calibrated **stroke IoU ≥ 0.38** or **symmetric chamfer ≤ 4.2 px** after content-crop, centroid alignment, and common resize (see below) |
| **Visual (final)** | **Manual** review of each contact sheet under `sheets/rust/` — geometry may match while labels/TeX/assets still differ from Penrose PNGs |

### Visual metric (v2)

1. Rasterize Rust SVG with [resvg](https://github.com/RazrFalcon/resvg) at the reference PNG size (letterboxed, uniform scale).
2. Content-crop both images (luma &lt; 248).
3. Translate Rust crop so stroke centroids match (±1 px).
4. Resize both crops to a common canvas (max width/height).
5. Binarize strokes (luma &lt; 215); report **IoU** and mean **chamfer** distance (px) on stroke pixels.
6. **Pass** when `iou ≥ 0.38` **or** `chamfer ≤ 4.2` (calibrated on ~20 geometry-heavy sheets; still fails on label/asset-heavy figures until renderer catches Penrose).

## Running the harness

```bash
cargo build -p kfig-core --release --bins

# Full corpus (slow; writes corpus/coverage-rust.json and sheets/rust/* on low score)
cargo run -p kfig-core --release --bin kfig-coverage

# CI fast slice (3 figures, no sheets)
cargo run -p kfig-core --release --bin kfig-coverage -- --fast --no-sheets
```

## Playground (main + PR #3)

React/Vite playground under `playground/src`; corpus entries come from `python3 tools/update-playground-manifest.py` → `playground/examples.json` (185 examples: specs + examples + **156** corpus figures).

## Latest snapshot (2026-12-02, `cursor/rust-corpus-coverage-7137`)

**Solve (release, 35s subprocess cap, 156 corpus specs):** **142 / 156** `kfig-solve` ok, **14** timeout, **0** hard fail — see `corpus/solve-scan-summary.json`.

| Bucket | Count |
|--------|------:|
| Solve ok | 142 |
| Timeout (35s outer cap) | 14 |
| Compile/solve error | 0 |

Recent fixes: `piece` builtin, `meet(graph,graph)` tangency + gap-gated `generic_meet`, scalar×point in `eval`, multi-panel **shared ppu** + `next=down`, solver start cap / skip polish, SVG **tex_svg** text (no `foreignObject` for harness raster), system fonts in `kfig-coverage`, IoU dilation pass.

**WASM:** build via `kfig-rs/kfig-wasm` (`getrandom` `js` feature), not `kfig-core` alone.

**Visual (automated v2):** still **≪ 155/156** — typical geometry-only figures show IoU ≈ 0.03–0.12 and chamfer ≫ 4.2 because Rust SVG omits Penrose MathJax/Hangul labels and asset art differs in px. Sheets under `sheets/rust/` remain the review surface.

**Target ≥155/156 end-to-end:** **not reached** — solver timeouts (14) and renderer parity (labels, arcs, dashes, TeX, assets) still open.

## Known slow figures (timeout at 35s cap)

See `corpus/solve-scan-summary.json` → `fails` entries tagged `TIMEOUT` (2022–2026 기하 cluster, incl. `2026-june-기하-p11-q28-f145` / `f146`).

## Playground / PR #3

`tools/update-playground-manifest.py` adds all **156** corpus entries to `playground/examples.json` (`corpus/figures/<fid>/spec.kfig`, thumb `python.png`). If PR #3 (React playground) merges first, rebase onto `main` and re-run the manifest script.