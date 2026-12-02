#!/usr/bin/env python3
"""Build comparison sheets: Python reference PNG (sheets/) vs Rust SVG raster."""
from __future__ import annotations

import glob
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "parity"
RENDER = ROOT / "target" / "release" / "kfig-render"

try:
    import cairosvg
except ImportError:
    subprocess.check_call([sys.executable, "-m", "pip", "install", "cairosvg", "-q"])
    import cairosvg

try:
    from PIL import Image, ImageDraw, ImageFont
except ImportError:
    subprocess.check_call([sys.executable, "-m", "pip", "install", "pillow", "-q"])
    from PIL import Image, ImageDraw, ImageFont


def rust_svg(spec: Path) -> bytes:
    svg_path = OUT / f"{spec.stem}.svg"
    subprocess.run(
        [str(RENDER), str(spec), "-o", str(svg_path)],
        cwd=ROOT,
        check=True,
        capture_output=True,
    )
    return cairosvg.svg2png(bytestring=svg_path.read_bytes(), scale=1.0)


def make_sheet(name: str, left: Image.Image, right: Image.Image, label_l: str, label_r: str) -> Image.Image:
    h = max(left.height, right.height) + 40
    w = left.width + right.width + 20
    sheet = Image.new("RGB", (w, h), "white")
    sheet.paste(left, (0, 30))
    sheet.paste(right, (left.width + 20, 30))
    draw = ImageDraw.Draw(sheet)
    draw.text((4, 4), label_l, fill="black")
    draw.text((left.width + 24, 4), label_r, fill="black")
    return sheet


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    if not RENDER.exists():
        print("Build kfig-render: cargo build -p kfig-core --release --bin kfig-render", file=sys.stderr)
        subprocess.check_call(
            ["cargo", "build", "-p", "kfig-core", "--release", "--bin", "kfig-render"],
            cwd=ROOT,
        )
    specs = sorted(glob.glob(str(ROOT / "specs" / "*.kfig")))
    examples = sorted(glob.glob(str(ROOT / "examples" / "*.kfig")))
    if os.environ.get("CI") == "true":
        # Full corpus offline; CI builds representative contact sheet within timeout.
        specs = [s for s in specs if any(x in s for x in ("sept-12-55", "june-10-84", "csat-14-204"))]
        examples = [s for s in examples if "2025-june" in s][:1]
    ok, miss = 0, 0
    contact = []
    for spec_path in specs + examples:
        spec = Path(spec_path)
        stem = spec.stem
        ref = ROOT / "sheets" / f"{stem}.png"
        if not ref.exists():
            ref = ROOT / "examples" / f"{stem}.png"
        if not ref.exists():
            miss += 1
            continue
        left = Image.open(ref).convert("RGB")
        try:
            png = rust_svg(spec)
            right = Image.open(__import__("io").BytesIO(png)).convert("RGB")
        except Exception as e:
            print(f"skip {stem}: {e}", file=sys.stderr)
            continue
        sheet = make_sheet(stem, left, right, f"Python ref ({ref.name})", "Rust WASM/SVG")
        out = OUT / f"{stem}_parity.png"
        sheet.save(out)
        contact.append(out)
        ok += 1
    if contact:
        cols = 2
        thumb_w = 380
        rows = []
        row = []
        for p in contact:
            im = Image.open(p).convert("RGB")
            ratio = thumb_w / im.width
            im = im.resize((thumb_w, int(im.height * ratio)), Image.Resampling.LANCZOS)
            row.append(im)
            if len(row) == cols:
                rows.append(row)
                row = []
        if row:
            rows.append(row)
        total_h = sum(max(r.height for r in row) for row in rows)
        total_w = cols * thumb_w + (cols - 1) * 8
        montage = Image.new("RGB", (total_w, total_h), "white")
        y = 0
        for row in rows:
            x = 0
            rh = max(im.height for im in row)
            for im in row:
                montage.paste(im, (x, y))
                x += thumb_w + 8
            y += rh
        montage.save(OUT / "parity_contact.png")
    print(f"parity sheets: {ok} built, {miss} missing reference PNG")


if __name__ == "__main__":
    main()