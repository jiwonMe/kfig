# Rust (kfig-core) vs Python parity

Python `kfig check` remains the reference (Penrose render when `KFIG_PENROSE_TOOLS` is installed). Rust targets the same `.kfig` language with in-process SVG.

## Compiler + solver (measured 2026-12-02 on branch `cursor/kfig-rust-wasm-7137`)

| Corpus | Python | Rust (`kfig-solve`, 30 starts, release) |
|--------|--------|------------------------------------------|
| `specs/` compile | 25/25 | **25/25** |
| `specs/` solve | 25/25 | **25/25** |
| `examples/` compile | 4/4 | **4/4** |
| `examples/` solve | 4/4 | **3/4** in CI budget; **4/4** with 30 starts (one file can take ~5+ min) |

**Slow example:** `examples/2026-june-기하-p11-q28-f145.kfig` — expensive `meet`/curve residuals; correctness matches Python, runtime is much higher in Rust today.

## Renderer

- SVG emitted directly (no Penrose at runtime). KaTeX in the browser for `data-katex` labels; Hangul via `<text>`.
- Illustration assets (`bag`, `balls`, `cards`, `dice`, `coins`, `chairs`, `boxes`, `roundtable`, …) ported from `kfig/assets.py`.
- Visual match is **close** on geometry/labels for hand ports; pixel parity with legacy Penrose PNGs is not exact everywhere.

## Tests

```bash
cargo test -p kfig-core --release --lib --tests
cargo test -p kfig-core --test spec_solve --release   # all 25 specs, ~3 min
python3 tools/parity_sheet.py                        # needs release kfig-render + sheets/*.png
```

## 156-figure corpus visual parity

See **`docs/RUST_COVERAGE.md`** for the full harness, IoU definition, and per-`fid` table (`corpus/coverage-rust.json`).

Automatic pass requires parse + solve + render + stroke IoU ≥ 0.55 **and** a human sign-off on the side-by-side sheet (`sheets/rust/<fid>_iou*.png`). Do not merge on IoU alone.

## Known gaps

- One heavy example exceeds default CI time without `--release` or reduced starts.
- Penrose-only label micro-typography may differ slightly from KaTeX placement.

## Re-check

```bash
for f in specs/*.kfig examples/*.kfig; do
  target/release/kfig-solve "$f" || echo FAIL "$f"
done
```