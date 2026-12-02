"""sheets/llm_*.png: KICE original | hand port | Opus-written spec (with debiased judge scores)."""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw
import sheets as S
HERE = S.HERE
J = json.load(open(f"{HERE}/llm/judge.json")); rows = []
for iid in J:
    log = json.load(open(f"{HERE}/llm/{iid}/log.json")); r = [x for x in log if x["ok"]][-1]["round"]
    cols = [("KICE original", f"{S.ROOT}/{S.man[iid]['crop']}"), (f"hand port (judge {J[iid]['hand']['overall']})", f"{HERE}/renders/{iid}/{iid}.png"),
            (f"Opus-written spec, round {r} (judge {J[iid]['llm']['overall']})", f"{HERE}/llm/{iid}/r{r}/r{r}.png")]
    ims = [(t, S.fit(p)) for t, p in cols]; cw = [max(i.width, 300) for _, i in ims]
    out = Image.new("RGB", (sum(cw) + 120, S.H + 90), "white"); d = ImageDraw.Draw(out)
    d.text((30, 10), f"{iid} · {S.man[iid]['category']}", fill="black", font=S.font(22)); x = 30
    for (t, i), w in zip(ims, cw):
        d.text((x, 44), t, fill="#555", font=S.font(16)); out.paste(i, (x, 75)); x += w + 30
    rows.append(out)
for pg in range(0, len(rows), 4):
    ch = rows[pg:pg + 4]; W = max(r.width for r in ch); page = Image.new("RGB", (W, sum(r.height for r in ch)), "white"); y = 0
    for r in ch: page.paste(r, (0, y)); y += r.height
    page.save(f"{HERE}/sheets/llm_{pg // 4 + 1}.png")
print(len(rows))
