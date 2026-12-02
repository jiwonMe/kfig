"""Comparison sheets: original KICE crop | old declarative Penrose (sem, last round) | KFig render.
usage: python3 tools/sheets.py            -> sheets/<id>.png for every spec + sheets/all_*.png pages"""
import json, os, sys, glob
from PIL import Image, ImageDraw, ImageFont
ROOT = "/workspace/penrose-kice"
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
man = json.load(open(f"{ROOT}/items_manifest.json"))
man = {m["id"]: m for m in (man if isinstance(man, list) else man["items"])}
sem = {s["id"]: s for s in json.load(open(f"{ROOT}/analysis/sem_summary.json"))}
FONT = None
for f in ["/usr/share/fonts/truetype/nanum/NanumGothic.ttf", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
          "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
    if os.path.exists(f): FONT = f; break
def font(n): return ImageFont.truetype(FONT, n) if FONT else ImageFont.load_default()
H = 360
def fit(p):
    im = Image.open(p).convert("RGB")
    s = H / im.height
    if im.width * s > 560: s = 560 / im.width
    return im.resize((max(1, int(im.width * s)), max(1, int(im.height * s))), Image.LANCZOS)
def sheet(iid):
    m = man[iid]
    cols = [("KICE original", f"{ROOT}/{m['crop']}")]
    s = sem.get(iid)
    if s and s.get("last_png") and os.path.exists(f"{ROOT}/items/{iid}/rounds/{s['last_png']}"):
        cols.append((f"old declarative Penrose (score {s['sem_last']['overall'] if s.get('sem_last') else '?'})",
                     f"{ROOT}/items/{iid}/rounds/{s['last_png']}"))
    kp = f"{HERE}/renders/{iid}/{iid}.png"
    if os.path.exists(kp): cols.append(("KFig (this framework)", kp))
    ims = [(t, fit(p)) for t, p in cols]
    ims = [(t, i) for t, i in ims if i.width > 60 or t.startswith("KICE")]   # skip degenerate old renders
    colw = [max(i.width, 260) for _, i in ims]
    W = sum(colw) + 30 * (len(ims) + 1)
    out = Image.new("RGB", (W, H + 90), "white"); d = ImageDraw.Draw(out)
    d.text((30, 10), f"{iid}  ·  {m.get('category', '')}", fill="black", font=font(22))
    x = 30
    for (t, i), cw in zip(ims, colw):
        d.text((x, 44), t, fill="#555", font=font(16))
        out.paste(i, (x, 75)); d.rectangle([x - 1, 74, x + i.width, 75 + i.height], outline="#ccc")
        x += cw + 30
    out.save(f"{HERE}/sheets/{iid}.png"); return out
if __name__ == "__main__":
    ids = sys.argv[1:] or sorted(os.path.basename(p)[:-5] for p in glob.glob(f"{HERE}/specs/*.kfig"))
    rows = [sheet(i) for i in ids]
    for pg in range(0, len(rows), 5):
        chunk = rows[pg:pg + 5]; W = max(r.width for r in chunk)
        page = Image.new("RGB", (W, sum(r.height for r in chunk)), "white"); y = 0
        for r in chunk: page.paste(r, (0, y)); y += r.height
        page.save(f"{HERE}/sheets/all_{pg // 5 + 1}.png")
    print(len(rows), "sheets")
