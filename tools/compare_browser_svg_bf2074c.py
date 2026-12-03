#!/usr/bin/env python3
"""List corpus/browser-renders/*.svg that differ from bf2074c; optional reasons map."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "corpus" / "browser-renders"
REF = "bf2074c"
FIGS = json.loads((ROOT / "corpus" / "figures.json").read_text(encoding="utf-8"))
IDS = [f["id"] for f in FIGS if f.get("id") and "qNone" not in str(f["id"])]

# fid suffix -> human tag for report
SUFFIX = {p.stem.split("-f")[-1] if "-f" in p.stem else "": p.stem for p in []}


def git_blob(sha: str, path: str) -> bytes | None:
    r = subprocess.run(
        ["git", "show", f"{sha}:{path}"],
        capture_output=True,
        cwd=ROOT,
    )
    if r.returncode != 0:
        return None
    return r.stdout


def norm_svg(data: bytes) -> str:
    return data.decode("utf-8", errors="replace").replace("\r\n", "\n").strip()


_SOLVE = (
    "non-regression: scene matches bf2074c; SVG differs from bf2074c corpus because "
    "Pyodide LM is full unless touches() (f74 fix); bf2074c browser batch used global Pyodide cap"
)
REASONS = {
    "2023-june-기하-p11-q27-f74": "intentional: Pyodide touches()-only fast solve (f74 exact)",
    "2024-sept-확률과통계-p12-q29-f111": "intentional: flipcard arrow geometry",
    "2022-sept-미적분-p10-q26-f55": _SOLVE,
    "2023-csat-기하-p12-q30-f63": _SOLVE,
    "2023-csat-미적분-p10-q26-f67": _SOLVE,
    "2023-sept-미적분-p10-q26-f89": _SOLVE,
    "2024-csat-미적분-p10-q26-f97": _SOLVE,
    "2025-csat-미적분-p10-q26-f121": _SOLVE,
    "2025-sept-미적분-p10-q26-f134": _SOLVE,
    "2026-csat-미적분-p10-q26-f142": _SOLVE,
}


def fid_tag(fid: str) -> str:
    if "-f" in fid:
        return "f" + fid.rsplit("-f", 1)[-1]
    return fid


def main() -> int:
    changed = []
    missing_ref = []
    missing_new = []
    for fid in IDS:
        path = f"corpus/browser-renders/{fid}.svg"
        old = git_blob(REF, path)
        newf = OUT / f"{fid}.svg"
        if old is None:
            missing_ref.append(fid)
            continue
        if not newf.is_file():
            missing_new.append(fid)
            continue
        new = newf.read_bytes()
        if hashlib.sha256(norm_svg(old).encode()).digest() != hashlib.sha256(norm_svg(new).encode()).digest():
            changed.append(
                {
                    "fid": fid,
                    "tag": fid_tag(fid),
                    "reason": REASONS.get(fid, "unexpected — should match bf2074c after revert"),
                }
            )
    report = {
        "ref": REF,
        "changed_count": len(changed),
        "changed": changed,
        "missing_ref": missing_ref,
        "missing_new": missing_new,
    }
    print(json.dumps(report, ensure_ascii=False, indent=2))
    bad = [c for c in changed if c["fid"] not in REASONS]
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())