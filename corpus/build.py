"""Inventory of every figure in the 51 KICE PDFs (2021-2026 수능 + 6/9월 모평).
figs_uniq.json lists 241 unique embedded images; KICE often splits one figure into several images, so
images on the same page/column that touch are merged into one *figure*. Output:
  corpus/figures.json   one entry per figure: id, member image indices, pdf/page/item, clip, crop & item paths
  corpus/crops/<id>.png the figure region rendered from the PDF (vector labels included)
  corpus/items/<id>.png the whole item (problem text + figure) for generation"""
import pymupdf, json, os, re, collections
SRC = "/workspace/penrose-kice/sources"; HERE = os.path.dirname(os.path.abspath(__file__))
U = json.load(open(f"{SRC}/figs_uniq.json"))
os.makedirs(f"{HERE}/crops", exist_ok=True); os.makedirs(f"{HERE}/items", exist_ok=True)
docs = {}
def doc(fn):
    if fn not in docs: docs[fn] = pymupdf.open(f"{SRC}/pdf/{fn}")
    return docs[fn]
def item_numbers(p):
    W = p.rect.width; out = []
    for b in p.get_text("dict")["blocks"]:
        for l in b.get("lines", []):
            t = "".join(s["text"] for s in l["spans"]).strip()
            m = re.match(r"^(\d{1,2})\s*\.", t)
            if m and 1 <= int(m.group(1)) <= 30 and l["bbox"][0] < (W / 2 - 150 if l["bbox"][0] < W / 2 else W - 150):
                out.append((int(m.group(1)), l["bbox"]))
    return out
groups = collections.OrderedDict()
for i, o in enumerate(U):
    p = doc(o["pdf"])[o["page"] - 1]; W = p.rect.width
    col = 0 if (o["bbox"][0] + o["bbox"][2]) / 2 < W / 2 else 1
    r = pymupdf.Rect(o["bbox"])
    key = None
    for k, g in groups.items():
        if g["pdf"] == o["pdf"] and g["page"] == o["page"] and g["col"] == col:
            R = g["rect"]
            if r.x0 < R.x1 + 12 and r.x1 > R.x0 - 12 and r.y0 < R.y1 + 12 and r.y1 > R.y0 - 12 and (o["item"] == g["item"]):
                key = k; break
    if key is None:
        key = len(groups); groups[key] = dict(pdf=o["pdf"], page=o["page"], col=col, rect=r, members=[], item=o["item"], meta=o)
    else:
        groups[key]["rect"] |= r
    groups[key]["members"].append(i)
figs = []
for k, g in groups.items():
    o = g["meta"]; p = doc(g["pdf"])[g["page"] - 1]; W, H = p.rect.width, p.rect.height
    r = g["rect"]; r = pymupdf.Rect(r.x0 - 8, r.y0 - 8, r.x1 + 8, r.y1 + 8) & p.rect
    fid = f"{o['gradeYear']}-{o['exam']}-{o['sub']}-p{g['page']}-q{g['item']}-f{k}"
    pix = p.get_pixmap(clip=r, matrix=pymupdf.Matrix(3, 3), colorspace=pymupdf.csGRAY); pix.save(f"{HERE}/crops/{fid}.png")
    # whole item: from its number down to the next item number in the same column (or the page bottom)
    nums = [(n, bb) for n, bb in item_numbers(p) if (0 if bb[0] < W / 2 else 1) == g["col"]]
    top = [bb for n, bb in nums if n == g["item"] and bb[1] <= r.y0 + 5]
    y0 = top[-1][1] - 4 if top else max(60, r.y0 - 200)
    below = [bb[1] for n, bb in nums if bb[1] > max(r.y1, y0 + 20)]
    y1 = min(below) - 4 if below else min(H - 40, r.y1 + 220)
    x0, x1 = (20, W / 2 + 4) if g["col"] == 0 else (W / 2 - 4, W - 20)
    ir = pymupdf.Rect(min(x0, r.x0), y0, max(x1, r.x1), max(y1, r.y1 + 4)) & p.rect
    pix = p.get_pixmap(clip=ir, matrix=pymupdf.Matrix(2.2, 2.2), colorspace=pymupdf.csGRAY); pix.save(f"{HERE}/items/{fid}.png")
    figs.append(dict(id=fid, members=g["members"], pdf=g["pdf"], also=o.get("also", []), page=g["page"], item=g["item"],
                     year=o["gradeYear"], exam=o["exam"], sub=o["sub"], clip=[round(v, 1) for v in r],
                     crop=f"corpus/crops/{fid}.png", item_img=f"corpus/items/{fid}.png"))
json.dump(figs, open(f"{HERE}/figures.json", "w"), ensure_ascii=False, indent=1)
print(len(U), "images ->", len(figs), "figures")
