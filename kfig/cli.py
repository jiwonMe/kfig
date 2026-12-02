"""kfig CLI.
  kfig check  spec.kfig            validate + solve, print LLM-readable diagnostics (exit 1 on error)
  kfig render spec.kfig -o out/    validate, solve, emit Penrose trio, render SVG + PNG
"""
from __future__ import annotations
import argparse, sys, os, json, time
from .model import build
from .errors import KFigError

def diagnose(panels):
    """Return (errors, notes) after solving. Errors = facts that cannot all hold."""
    errs, notes = [], []
    for p in panels:
        tag = f"[figure {p.index + 1}] " if len(panels) > 1 else ""
        for st, v, msg in p.violations:
            if msg: errs.append(f"line {st.line}: `{st.src}` cannot be constructed: {msg}")
            else: errs.append(f"line {st.line}: `{st.src}` is violated by {v:.3g} — the facts contradict each other or the wrong branch was chosen "
                              "(check numbers, which=/other= selectors, or remove an over-constraining fact)")
        for w in p.warnings: notes.append(tag + "note: " + w)
        for movers in p.dof:
            if movers:
                notes.append(tag + f"note: under-determined — {', '.join(movers)} can still move; a representative position was chosen by convention. "
                             "Fine if the problem leaves it free; otherwise add the missing fact (or `prefer ...` to steer it).")
    return errs, notes

def run(path, outdir=None, render=True, quiet=False, seed=0):
    text = open(path, encoding="utf-8").read()
    t0 = time.time()
    try:
        panels = build(text)
        for p in panels:
            try:
                p.solve(seed=seed)
            except KFigError as e:
                if e.line is None and len(panels) > 1: e.msg = f"[figure {p.index + 1}] " + e.msg
                raise
    except KFigError as e:
        return {"ok": False, "stage": "compile", "errors": [e.format()], "notes": []}
    errs, notes = diagnose(panels)
    res = {"ok": not errs, "stage": "solve", "errors": errs, "notes": notes, "secs": round(time.time() - t0, 2)}
    if errs or not render: return res
    from .render import render as do_render
    try:
        out = do_render(panels, outdir or os.path.splitext(path)[0] + "_out", name=os.path.splitext(os.path.basename(path))[0])
        res["output"] = out; res["stage"] = "render"
    except KFigError as e:
        res.update(ok=False, stage="render", errors=[e.format()])
    except Exception as e:
        res.update(ok=False, stage="render", errors=[f"render failed: {e}"])
    res["secs"] = round(time.time() - t0, 2)
    return res

def main(argv=None):
    ap = argparse.ArgumentParser(prog="kfig")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check"); c.add_argument("spec")
    r = sub.add_parser("render"); r.add_argument("spec"); r.add_argument("-o", "--out")
    r.add_argument("--seed", type=int, default=0)
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    res = run(a.spec, getattr(a, "out", None), render=(a.cmd == "render"), seed=getattr(a, "seed", 0))
    if a.json: print(json.dumps(res, ensure_ascii=False, indent=1))
    else:
        for e in res["errors"]: print("error: " + e)
        for n in res["notes"]: print(n)
        if res["ok"]: print("ok" + (f" -> {res.get('output')}" if res.get("output") else "") + f"  ({res.get('secs')}s)")
    sys.exit(0 if res["ok"] else 1)

if __name__ == "__main__":
    main()
