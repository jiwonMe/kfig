# Rust KFig — 156-figure corpus coverage

Python reference on this corpus: **155/156** pass (`corpus/figures/index.json`; the lone Python fail is `2024-csat-기하-p11-q28-f94`).

Rust progress is tracked with `kfig-coverage` (parse → solve → SVG → rasterize → compare to `python.png`).

## Pass criteria

| Stage | Criterion |
|-------|-----------|
| **Parse** | `build(spec)` succeeds |
| **Solve** | `panel.solve(30, seed)` finishes; hard residual budget same as `kfig-solve` |
| **Render** | `render_source` produces SVG |
| **Visual (auto)** | Stroke **IoU ≥ 0.55** on content-cropped, size-aligned binarized PNGs (see below) |
| **Visual (final)** | **Manual** review of each contact sheet under `sheets/rust/` — automatic IoU alone is **not** sufficient because Penrose vs in-process SVG differ in margins and label rasterization |

### IoU metric (automatic)

1. Rasterize Rust SVG with [resvg](https://github.com/RazrFalcon/resvg) at the reference PNG size.
2. Crop both images to the ink bounding box (pixels with luma &lt; 248).
3. Resize crops to a common canvas (max width/height of the pair).
4. Binarize strokes at luma &lt; 215; compute intersection-over-union of stroke pixels.

Tune threshold only together with manual sheet review (`docs/RUST_PARITY.md`).

## Running the harness

```bash
cargo build -p kfig-core --release --bins

# Full corpus (slow; writes corpus/coverage-rust.json and sheets/rust/* on low IoU)
cargo run -p kfig-core --release --bin kfig-coverage

# CI fast slice (3 figures, no sheets)
cargo run -p kfig-core --release --bin kfig-coverage -- --fast --no-sheets
```

## Latest automated snapshot (2026-12-02, `cursor/rust-corpus-coverage-7137`)

**Solve pipeline (30s cap, 155 Python-pass specs):** **136 / 155** `kfig-solve` ok, **14** timeout, **5** hard fail — see `corpus/solve-scan-summary.json`.

| Bucket | Count |
|--------|------:|
| Solve ok | 136 |
| Timeout (30s) | 14 |
| Compile/solve error | 5 |

Timeouts cluster on multi-constraint plane figures (2022–2026 기하) plus **`2026-june-기하-p11-q28-f145`**. Failures include construction probe errors and two `expected number` compile issues (`2025-csat-기하-p11-q28-f116`, `2026-sept-기하-p11-q28-f155`).

**Visual IoU (automated):** resvg raster + stroke IoU is **not yet calibrated** to Penrose `python.png` (typical IoU ≈ 0.05–0.15 on spot checks). **Contact sheets** under `sheets/rust/` are the review surface until margins and label rasterization align.

**Target ≥155/156:** not reached in this PR — harness, corpus wiring, `meet(graph,graph)` fast path, LM `nfev` cap, and playground **185** examples are landed; remaining work is solver throughput (f145), construction failures, and renderer/visual alignment.

## Known hard figures

| `fid` | Issue |
|-------|--------|
| `2026-june-기하-p11-q28-f145` | Multi-param ellipse meet; solve can exceed 10s in Rust (LM + implicit sampling) |
| `2021-sept-가형-p5-q13-f18` | `meet(graph, graph)` — fast root finder added; still slower than Python |
| `2021-sept-가형-p11-q28-f20` | Construction probe fail — under investigation |

## Playground

`tools/update-playground-manifest.py` adds all **156** corpus entries to `playground/examples.json` (`corpus/figures/<fid>/spec.kfig`, thumb `python.png`).