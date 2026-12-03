#!/usr/bin/env python3
"""Crop uniform white border from a PNG (kfig corpus trim step)."""
from __future__ import annotations

import sys

from PIL import Image


def main():
    if len(sys.argv) < 2:
        return
    path = sys.argv[1]
    im = Image.open(path).convert("RGBA")
    bg = Image.new("RGBA", im.size, (255, 255, 255, 255))
    diff = Image.chops.difference(im, bg)
    bbox = diff.getbbox()
    if not bbox:
        return
    pad = 2
    x0 = max(0, bbox[0] - pad)
    y0 = max(0, bbox[1] - pad)
    x1 = min(im.size[0], bbox[2] + pad)
    y1 = min(im.size[1], bbox[3] + pad)
    im.crop((x0, y0, x1, y1)).convert("RGB").save(path, "PNG")


if __name__ == "__main__":
    main()