# Rust KFig — 156-figure corpus coverage

Python reference on this corpus: **155/156** pass (`corpus/figures/index.json`; the lone Python fail is `2024-csat-기하-p11-q28-f94`).

## Pass criteria (current)

| Stage | Criterion |
|-------|-----------|
| **Parse** | `build(spec)` succeeds |
| **Solve** | `panel.solve` finishes; residual in `corpus/rust-renders/status.json` |
| **Render** | `render_from_panels` → SVG + white-background PNG (same size as `python.png`) |
| **Visual (release)** | **LLM judge** on your side (exam crop vs Rust PNG, mean ≥ 7/10) — same as Python 155/156 gate |
| **Visual (auto)** | Stroke IoU/chamfer in `status.json` (`iou_diag`, `chamfer_diag`) — **diagnostic only**, not a pass/fail gate |

Rust artifacts live under `corpus/rust-renders/`:

- `<fid>.svg`, `<fid>.png`
- `status.json` — per figure: `solve_ok`, `solve_ms`, `render_ok`, `residual`, optional IoU/chamfer diagnostics

## Running the harness

```bash
cargo build -p kfig-core --release --bins
target/release/kfig-coverage              # full corpus export
target/release/kfig-coverage --only '<fid>'
target/release/kfig-coverage --fast       # small sample
```

Fonts for deterministic rasterization: `kfig-rs/kfig-core/fonts/` (bundled Noto Sans KR + DejaVu Serif).

## Playground

React/Vite under `playground/src`; manifest via `python3 tools/update-playground-manifest.py` → `playground/examples.json` (185 entries including 156 corpus figures).

## WASM

`cd kfig-rs/kfig-wasm && cargo build --release --target wasm32-unknown-unknown`