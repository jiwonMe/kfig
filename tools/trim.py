#!/usr/bin/env python3
"""Crop PNG content bbox (penrose-kice tools/trim.py: invert threshold 16, margin 24)."""
from __future__ import annotations

import sys

from PIL import Image, ImageOps

THRESH = 16
MARGIN = 24


def trim(path: str) -> None:
    im = Image.open(path).convert("RGBA")
    gray = ImageOps.grayscale(im.convert("RGB"))
    inv = ImageOps.invert(gray)
    mask = inv.point(lambda p: 255 if p > THRESH else 0)
    bbox = mask.getbbox()
    if not bbox:
        return
    x0 = max(0, bbox[0] - MARGIN)
    y0 = max(0, bbox[1] - MARGIN)
    x1 = min(im.size[0], bbox[2] + MARGIN)
    y1 = min(im.size[1], bbox[3] + MARGIN)
    im.crop((x0, y0, x1, y1)).convert("RGB").save(path, "PNG")


if __name__ == "__main__":
    if len(sys.argv) >= 2:
        trim(sys.argv[1])