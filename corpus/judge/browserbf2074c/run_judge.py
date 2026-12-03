#!/usr/bin/env python3
"""Two-call Opus judge of browser Python+Penrose KFig renders (commit 31b159e),
plus Python's confirm step: if the first pair mean is under 7, run one more
independent confirm pair and pass if that confirm mean is at least 7.

Pass (without confirm) = official-pipeline PNG exists AND render_ok AND first-pair mean >= 7.
Pass (with confirm) = same, or confirm-pair mean >= 7 after a first-pair miss.
solve_ok is treated as true whenever render succeeded. f39 (render timeout) is a fail
unless a fresh official-pipeline PNG exists from a successful browser render.

Logs go to gen/browserbf2074c/calls.jsonl (never gen/calls.jsonl). Does not modify other files under kice-figure.
"""
from __future__ import annotations

import argparse
import concurrent.futures as cf
import json
import os
import re
import sys
import time

HERE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(HERE, "gen", "browserbf2074c")
CLONE = "/workspace/kfig-browser3"
STATUS_PATH = os.path.join(CLONE, "corpus", "browser-renders", "status.json")
RUST_DIR = os.path.join(HERE, "gen", "browserbf2074c", "pngs")
PY_DIR = os.path.join(CLONE, "corpus", "figures")
COMMIT = "bf2074c"

sys.path.insert(0, "/workspace/penrose-kice/driver")
import opus  # noqa: E402
import importlib.util as _ilu

_spec = _ilu.spec_from_file_location(
    "llm_timeout", os.path.join(HERE, "gen", "llm_timeout.py")
)
_lt = _ilu.module_from_spec(_spec)
_spec.loader.exec_module(_lt)
_lt.install(opus)

# MUST set before any chat(); never use gen/calls.jsonl
opus.LOG = os.path.join(OUT, "calls.jsonl")

# Exact rubric from gen/judge.py
RUBRIC = """Image 1 is an ORIGINAL figure from a Korean CSAT (KICE) math exam. Image 2 is a re-drawing produced by a figure compiler.
Judge whether image 2 is a faithful re-drawing that could replace image 1 in the exam.
Score 1-10 each:
- geometry: same objects and configuration (same curves/shapes, same relative positions, proportions close, nothing missing or extra)
- labels: same labels/text present, readable, attached to the right objects, no overlaps/collisions
- style: KICE look (line weights, dashed/solid as in the original, shading where the original shades)
- overall: 9-10 = interchangeable; 7-8 = faithful with minor cosmetic differences; 5-6 = recognisable but a noticeable error
  (missing/extra object, wrong label, clear proportion problem, collision); <=4 = wrong or broken.
Pixel-identical art is NOT required for illustrations (bags, dice, cards, chairs, coins): judge whether the same items, counts,
numbers, colours and arrangement are conveyed.
Reply with JSON only: {"geometry":n,"labels":n,"style":n,"overall":n,"problems":"short list of concrete problems, or none"}"""

FIGS = {f["id"]: f for f in json.load(open(os.path.join(HERE, "corpus", "figures.json")))}
EXCLUDED = json.load(open(os.path.join(HERE, "corpus", "excluded.json")))
PASS_THRESH = 7


def _one_call(fid: str, png: str, tag: str) -> dict:
    err = ""
    for _attempt in range(3):
        try:
            crop = os.path.join(HERE, FIGS[fid]["crop"])
            txt = opus.chat(
                [{"type": "text", "text": RUBRIC}, opus.img(crop), opus.img(png)],
                max_tokens=1200,
                tag=tag,
            )
            j = json.loads(re.search(r"\{.*\}", txt, re.S).group(0))
            if "overall" not in j:
                raise ValueError("no overall in " + txt[:200])
            for k in ("geometry", "labels", "style", "overall"):
                if k in j:
                    j[k] = float(j[k])
            j["problems"] = str(j.get("problems") or "")
            j["raw_ok"] = True
            return j
        except Exception as e:
            err = str(e)[:200]
    return {
        "overall": 0,
        "geometry": 0,
        "labels": 0,
        "style": 0,
        "problems": "judge failed " + err,
        "raw_ok": False,
    }


def judge_figure(row: dict, redo: bool = False) -> dict:
    fid = row["fid"]
    dest_dir = os.path.join(OUT, fid)
    dest = os.path.join(dest_dir, "judge.json")
    os.makedirs(dest_dir, exist_ok=True)
    if os.path.exists(dest) and not redo:
        return json.load(open(dest))

    png = os.path.join(RUST_DIR, f"{fid}.png")
    png_exists = os.path.exists(png) and os.path.getsize(png) > 0
    status_render_ok = bool(row.get("render_ok"))
    render_ok = status_render_ok and png_exists
    solve_ok = render_ok

    result = {
        "fid": fid,
        "solve_ok": solve_ok,
        "render_ok": render_ok,
        "status_render_ok": status_render_ok,
        "png_exists": png_exists,
        "error": row.get("error"),
        "render_path": png if render_ok else None,
        "residual": row.get("residual"),
        "solve_ms": row.get("solve_ms"),
        "render_ms": row.get("render_ms"),
        "calls": [],
        "confirm_calls": [],
        "score": 0,
        "confirm_score": None,
        "pass_without_confirm": False,
        "pass": False,
        "cause": None,
        "cause_without_confirm": None,
        "problems": "",
        "confirm_rescued": False,
    }

    if not render_ok:
        result["cause"] = "render_fail"
        result["cause_without_confirm"] = "render_fail"
        why = []
        if not status_render_ok:
            why.append("status render_ok=false" + (f" error={row.get('error')}" if row.get("error") else ""))
        if not png_exists:
            why.append("png missing")
        result["problems"] = "; ".join(why) or "render failed"
        json.dump(result, open(dest, "w"), ensure_ascii=False, indent=1)
        return result

    c1 = _one_call(fid, png, f"browserbf2074c-j1:{fid}")
    c2 = _one_call(fid, png, f"browserbf2074c-j2:{fid}")
    result["calls"] = [c1, c2]
    result["score"] = (float(c1.get("overall", 0)) + float(c2.get("overall", 0))) / 2
    result["problems"] = " | ".join(
        f"j{i+1}: {c.get('problems')}" for i, c in enumerate(result["calls"])
    )
    if result["score"] >= PASS_THRESH:
        result["pass_without_confirm"] = True
        result["pass"] = True
        result["cause"] = None
        result["cause_without_confirm"] = None
    else:
        result["pass_without_confirm"] = False
        result["cause_without_confirm"] = "judged_below_7"
        c3 = _one_call(fid, png, f"browserbf2074c-confirm:{fid}")
        c4 = _one_call(fid, png, f"browserbf2074c-confirm2:{fid}")
        result["confirm_calls"] = [c3, c4]
        result["confirm_score"] = (float(c3.get("overall", 0)) + float(c4.get("overall", 0))) / 2
        result["problems"] += " || " + " | ".join(
            f"c{i+1}: {c.get('problems')}" for i, c in enumerate(result["confirm_calls"])
        )
        if result["confirm_score"] >= PASS_THRESH:
            result["pass"] = True
            result["cause"] = None
            result["confirm_rescued"] = True
        else:
            result["pass"] = False
            result["cause"] = "judged_below_7"

    tmp = dest + ".tmp"
    json.dump(result, open(tmp, "w"), ensure_ascii=False, indent=1)
    os.replace(tmp, dest)
    return result


def write_summary(rows: list[dict]) -> dict:
    scope = rows
    n = len(scope)
    npass = sum(1 for r in scope if r["pass"])
    npass_nc = sum(1 for r in scope if r.get("pass_without_confirm"))
    by_cause = {}
    by_cause_nc = {}
    for r in scope:
        if not r["pass"]:
            by_cause[r["cause"] or "unknown"] = by_cause.get(r["cause"] or "unknown", 0) + 1
        if not r.get("pass_without_confirm"):
            c = r.get("cause_without_confirm") or r.get("cause") or "unknown"
            by_cause_nc[c] = by_cause_nc.get(c, 0) + 1
    fails = [r for r in scope if not r["pass"]]
    rescued = [r for r in scope if r.get("confirm_rescued")]
    summary = {
        "commit": COMMIT,
        "engine": "python-penrose-browser",
        "criterion_without_confirm": "render_ok AND official-pipeline PNG exists AND mean of two independent Opus overall scores >= 7/10 (solve_ok := render_ok)",
        "criterion_with_confirm": "same as without confirm, plus: if first-pair mean < 7, run one more independent confirm pair and pass if confirm mean >= 7",
        "criterion": "with confirm (Python 155/156 protocol); also reported without confirm",
        "model": "cc/claude-opus-5-5",
        "figures_in_scope": n,
        "figures_pass": npass,
        "figures_pass_with_confirm": npass,
        "figures_pass_without_confirm": npass_nc,
        "figure_coverage": round(npass / max(1, n), 4),
        "figure_coverage_without_confirm": round(npass_nc / max(1, n), 4),
        "failures_by_cause": by_cause,
        "failures_by_cause_without_confirm": by_cause_nc,
        "n_confirm_run": sum(1 for r in scope if r.get("confirm_calls")),
        "n_confirm_rescued": len(rescued),
        "confirm_rescued": [{"fid": r["fid"], "first_score": r["score"], "confirm_score": r.get("confirm_score")} for r in rescued],
        "solve_ok": sum(1 for r in scope if r["solve_ok"]),
        "render_ok": sum(1 for r in scope if r["render_ok"]),
        "judged": sum(1 for r in scope if r.get("calls")),
        "score_mean_all_judged": (
            round(
                sum(r["score"] for r in scope if r.get("calls"))
                / max(1, sum(1 for r in scope if r.get("calls"))),
                3,
            )
        ),
        "failing": [
            {
                "fid": r["fid"],
                "score": r["score"],
                "confirm_score": r.get("confirm_score"),
                "cause": r["cause"],
                "residual": r.get("residual"),
                "problems": r.get("problems", "")[:400],
            }
            for r in sorted(
                fails,
                key=lambda x: (0 if x["cause"] == "judged_below_7" else 1, x["score"], x["fid"]),
            )
        ],
        "failing_without_confirm": [
            {
                "fid": r["fid"],
                "score": r["score"],
                "confirm_score": r.get("confirm_score"),
                "confirm_rescued": bool(r.get("confirm_rescued")),
                "cause": r.get("cause_without_confirm") or r.get("cause"),
                "problems": r.get("problems", "")[:400],
            }
            for r in sorted(
                [r for r in scope if not r.get("pass_without_confirm")],
                key=lambda x: (0 if (x.get("cause_without_confirm") or x.get("cause")) == "judged_below_7" else 1, x["score"], x["fid"]),
            )
        ],
        "passing_scores": sorted(
            [{"fid": r["fid"], "score": r["score"], "confirm_score": r.get("confirm_score"), "confirm_rescued": bool(r.get("confirm_rescued"))} for r in scope if r["pass"]],
            key=lambda x: (x["score"], x["fid"]),
        ),
    }
    path = os.path.join(OUT, "summary.json")
    tmp = path + ".tmp"
    json.dump(summary, open(tmp, "w"), ensure_ascii=False, indent=1)
    os.replace(tmp, path)
    return summary


def font(sz):
    from PIL import ImageFont

    for p in (
        "/usr/share/fonts/truetype/sand-box/google/Nanum Myeongjo/NanumMyeongjo-Regular.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ):
        if os.path.exists(p):
            try:
                return ImageFont.truetype(p, sz)
            except Exception:
                continue
    return ImageFont.load_default()


def _fit(im, box):
    im = im.convert("RGB")
    im.thumbnail(box)
    return im


def build_sheets(results: list[dict], n_sheets: int = 4, per: int = 8) -> list[str]:
    from PIL import Image, ImageDraw

    judged = sorted(
        [r for r in results if r["cause"] == "judged_below_7"],
        key=lambda r: (r["score"], r["fid"]),
    )
    solves = sorted(
        [r for r in results if r["cause"] == "solve_fail"],
        key=lambda r: (-(r.get("residual") or 0), r["fid"]),
    )
    others = [r for r in results if (not r["pass"]) and r["cause"] not in ("judged_below_7", "solve_fail")]
    items = judged + solves + others
    items = items[: n_sheets * per]
    if not items:
        return []

    F = font(16)
    Fs = font(13)
    pad = 8
    col_w, img_h, cap_h, head_h = 420, 280, 58, 36
    cols = 3
    row_h = img_h + cap_h
    paths = []
    for pg in range(0, len(items), per):
        chunk = items[pg : pg + per]
        W = cols * col_w + pad * 2
        H = head_h + len(chunk) * row_h + pad
        S = Image.new("RGB", (W, H), "#f7f7f5")
        d = ImageDraw.Draw(S)
        d.rectangle([0, 0, W, head_h], fill="#111111")
        d.text(
            (pad, 8),
            f"Browser Python+Penrose {COMMIT} remaining fails  ({pg + 1}–{pg + len(chunk)} of {len(items)})   original | Python CLI | Browser",
            fill="white",
            font=F,
        )
        for i, r in enumerate(chunk):
            Y = head_h + i * row_h
            fid = r["fid"]
            cause = r["cause"] or ""
            score = r["score"]
            cscore = r.get("confirm_score")
            extra = f"  confirm {cscore}" if cscore is not None else ""
            label = (
                f"{fid}    {'score ' + str(score) + extra if r.get('calls') else cause}    {cause}"
            )
            color = "#8a1f1f"
            d.text((pad, Y + 4), label, fill=color, font=F)
            problems = (r.get("problems") or "")[:180].replace("\n", " ")
            d.text((pad, Y + 22), problems, fill="#444444", font=Fs)

            imgs = [
                os.path.join(HERE, FIGS[fid]["crop"]),
                os.path.join(PY_DIR, fid, "python.png"),
                os.path.join(RUST_DIR, f"{fid}.png"),
            ]
            captions = ["original", "Python", "Browser"]
            for c, (path, cap) in enumerate(zip(imgs, captions)):
                X = pad + c * col_w
                box = (col_w - 16, img_h - 28)
                if os.path.exists(path):
                    try:
                        im = _fit(Image.open(path), box)
                        cx = X + (col_w - im.width) // 2
                        cy = Y + cap_h + (img_h - 24 - im.height) // 2
                        S.paste(im, (cx, cy))
                    except Exception as e:
                        d.text((X + 8, Y + cap_h + 40), f"(open failed) {e}"[:60], fill="#888", font=Fs)
                else:
                    d.text((X + 8, Y + cap_h + 40), "(missing)", fill="#888", font=Fs)
                d.text((X + 8, Y + cap_h + img_h - 22), cap, fill="#222", font=Fs)
            d.line([(pad, Y + row_h - 1), (W - pad, Y + row_h - 1)], fill="#dddddd")
        outp = os.path.join(OUT, f"sheet_{pg // per + 1:02d}.png")
        S.save(outp, optimize=True)
        paths.append(outp)
    return paths


def load_status_rows() -> list[dict]:
    st = json.load(open(STATUS_PATH))
    figures = st.get("figures") or st.get("rows") or []
    by = {r["fid"]: r for r in figures}
    scope = [f["id"] for f in json.load(open(os.path.join(HERE, "corpus", "figures.json"))) if f["id"] not in EXCLUDED]
    missing = [i for i in scope if i not in by]
    if missing:
        raise SystemExit(f"status.json missing {len(missing)} in-scope fids e.g. {missing[:3]}")
    return [by[i] for i in scope]


def _oneline(r):
    if r.get("calls"):
        p = r["calls"][0].get("problems") or ""
    else:
        p = r.get("problems") or ""
    p = re.sub(r"\s+", " ", p).strip()
    m = re.split(r"(?<=[.!?])\s+", p)
    line = m[0] if m else p
    if len(line) > 180:
        line = line[:177] + "..."
    return line


def write_fail_list(results):
    lines = ["fid\tscore\tconfirm_score\tcause\tpass_without_confirm\tproblem"]
    fails = [r for r in results if not r["pass"]]
    fails.sort(key=lambda x: (0 if x["cause"] == "judged_below_7" else 1, x.get("score") if x.get("calls") else 99, -(x.get("residual") or 0), x["fid"]))
    for r in fails:
        score = r["score"] if r.get("calls") else ""
        cscore = r.get("confirm_score") if r.get("confirm_calls") else ""
        lines.append(f"{r['fid']}\t{score}\t{cscore}\t{r['cause']}\t{r.get('pass_without_confirm')}\t{_oneline(r)}")
    path = os.path.join(OUT, "fail_list.tsv")
    open(path, "w").write("\n".join(lines) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("-j", type=int, default=6)
    ap.add_argument("--redo", action="store_true")
    ap.add_argument("--only", default="")
    ap.add_argument("--sheets-only", action="store_true")
    ap.add_argument("--n-sheets", type=int, default=2)
    ap.add_argument("--per-sheet", type=int, default=8)
    a = ap.parse_args()

    os.makedirs(OUT, exist_ok=True)
    status_rows = load_status_rows()
    if a.only:
        want = set(a.only.split(","))
        status_rows = [r for r in status_rows if r["fid"] in want]

    if a.sheets_only:
        results = []
        for r in status_rows:
            p = os.path.join(OUT, r["fid"], "judge.json")
            if os.path.exists(p):
                results.append(json.load(open(p)))
        paths = build_sheets(results, n_sheets=a.n_sheets, per=a.per_sheet)
        print("sheets", paths)
        return

    todo = []
    done_early = []
    for r in status_rows:
        dest = os.path.join(OUT, r["fid"], "judge.json")
        if os.path.exists(dest) and not a.redo:
            done_early.append(json.load(open(dest)))
            continue
        png = os.path.join(RUST_DIR, f"{r['fid']}.png")
        render_ok = bool(r.get("render_ok")) and os.path.exists(png) and os.path.getsize(png) > 0
        if not render_ok:
            done_early.append(judge_figure(r, redo=a.redo))
        else:
            todo.append(r)

    print(
        f"prewritten={len(done_early)} to_judge={len(todo)} workers={a.j} log={opus.LOG}",
        flush=True,
    )

    results_by = {r["fid"]: r for r in done_early}
    t0 = time.time()
    nfin = 0
    with cf.ThreadPoolExecutor(max_workers=a.j) as ex:
        futs = {ex.submit(judge_figure, r, a.redo): r["fid"] for r in todo}
        for fut in cf.as_completed(futs):
            fid = futs[fut]
            try:
                res = fut.result()
            except Exception as e:
                res = {
                    "fid": fid,
                    "solve_ok": True,
                    "render_ok": True,
                    "calls": [],
                    "confirm_calls": [],
                    "score": 0,
                    "pass": False,
                    "pass_without_confirm": False,
                    "cause": "judge_error",
                    "cause_without_confirm": "judge_error",
                    "problems": str(e)[:200],
                }
                dest_dir = os.path.join(OUT, fid)
                os.makedirs(dest_dir, exist_ok=True)
                json.dump(res, open(os.path.join(dest_dir, "judge.json"), "w"), ensure_ascii=False, indent=1)
            results_by[fid] = res
            nfin += 1
            flag = "PASS" if res.get("pass") else "FAIL"
            rescued = " rescued" if res.get("confirm_rescued") else ""
            conf = f" confirm={res.get('confirm_score')}" if res.get("confirm_score") is not None else ""
            print(
                f"[{nfin}/{len(todo)}] {flag}{rescued} {fid} score={res.get('score')}{conf} {str(res.get('problems'))[:140]}",
                flush=True,
            )
            have = [results_by[r["fid"]] for r in status_rows if r["fid"] in results_by]
            if have:
                write_summary(have)

    all_results = []
    for r in status_rows:
        p = os.path.join(OUT, r["fid"], "judge.json")
        all_results.append(json.load(open(p)) if os.path.exists(p) else results_by[r["fid"]])
    summary = write_summary(all_results)
    paths = build_sheets(all_results, n_sheets=a.n_sheets, per=a.per_sheet)
    summary["sheets"] = paths
    json.dump(summary, open(os.path.join(OUT, "summary.json"), "w"), ensure_ascii=False, indent=1)
    write_fail_list(all_results)
    print(
        json.dumps(
            {
                "pass_with_confirm": summary["figures_pass_with_confirm"],
                "pass_without_confirm": summary["figures_pass_without_confirm"],
                "n": summary["figures_in_scope"],
                "coverage": summary["figure_coverage"],
                "n_confirm_run": summary["n_confirm_run"],
                "n_confirm_rescued": summary["n_confirm_rescued"],
                "failures_by_cause": summary["failures_by_cause"],
                "secs": round(time.time() - t0, 1),
                "sheets": paths,
            },
            ensure_ascii=False,
        ),
        flush=True,
    )


if __name__ == "__main__":
    main()
