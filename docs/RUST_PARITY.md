# Rust (kfig-core) vs Python parity

Python `kfig check` still passes **all 25** hand ports in `specs/` and all `examples/`. The Rust port targets the same corpus; gaps are tracked here.

## Compiler

After the `guide(P, x)` / `graph(f)` name-binding fix, **`cargo test -p kfig-core --test spec_compile`** should compile every file in `specs/`.

## Solver

Multi-start LM matches Python in spirit; full parity on the hardest meet/touches/3D figures is still in progress.

**Last measured** (release build, `kfig-solve` per file): about **17/25** specs solve end-to-end. Typical failures:

| Spec | Issue |
|------|--------|
| `2021-csat-14-2` | probe / meet configuration |
| `2022-csat-26-30` | construction probe |
| `2022-june-26-52` (×2 panels) | meet / multi-figure |
| `2022-june-28-53` | meet |
| `2023-csat-26-79` | 3D / facts |
| `2023-june-29-92` | solver |
| `2025-june-12-183`, `2025-june-13-185` | meet-heavy |
| `2026-csat-27-205`, `2026-csat-29-207` | space / cross-section stubs |

Re-check: `for f in specs/*.kfig; do cargo run -q -p kfig-core --bin kfig-solve -- "$f" || echo FAIL $f; done`

## Renderer

Rust emits **SVG directly** (no Penrose at runtime). Math labels use `data-katex` for KaTeX in the browser playground. Illustration assets (`bag`, `chair`, …) are stubbed; Python `kfig/assets.py` remains the reference for full asset art.

## Examples

The four files under `examples/` follow the same language; add them to parity runs as solver coverage improves.