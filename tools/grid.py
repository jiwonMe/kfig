"""Contact grid of images: python3 tools/grid.py out_prefix per_page path1 [path2 ...]  (labels = index:basename)"""
import sys, os
from PIL import Image, ImageDraw, ImageFont
out, per, paths = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13) if os.path.exists("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") else None
C, CW, CH = 5, 240, 220
for pg in range(0, len(paths), per):
    ch = paths[pg:pg + per]; rows = (len(ch) + C - 1) // C
    S = Image.new("RGB", (C * CW, rows * CH), "white"); d = ImageDraw.Draw(S)
    for k, p in enumerate(ch):
        im = Image.open(p).convert("RGB"); im.thumbnail((CW - 10, CH - 28))
        x, y = (k % C) * CW, (k // C) * CH
        S.paste(im, (x + 5, y + 5)); d.text((x + 5, y + CH - 20), f"{pg + k}:{os.path.basename(p)[:30]}", fill="red", font=F)
    S.save(f"{out}_{pg // per:02d}.png")
