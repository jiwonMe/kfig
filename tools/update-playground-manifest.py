#!/usr/bin/env python3
"""Regenerate playground/examples.json from specs/, examples/, and corpus/."""
from __future__ import annotations

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[1]
entries: list[dict] = []


def add_entry(eid: str, title: str, path: str, thumb: str | None) -> None:
    entries.append({"id": eid, "title": title, "path": path, "thumbnail": thumb})


for folder in ("specs", "examples"):
    for p in sorted((ROOT / folder).glob("*.kfig")):
        thumb = None
        for rel in (f"corpus/crops/{p.stem}.png", f"sheets/{p.stem}.png"):
            if (ROOT / rel).exists():
                thumb = rel
                break
        add_entry(f"{folder}/{p.name}", p.name, f"{folder}/{p.name}", thumb)

corpus_index = ROOT / "corpus" / "figures" / "index.json"
if corpus_index.exists():
    for row in json.loads(corpus_index.read_text(encoding="utf-8")):
        fid = row["fid"]
        sp = f"corpus/figures/{fid}/spec.kfig"
        thumb = f"corpus/figures/{fid}/python.png"
        if not (ROOT / thumb).exists():
            thumb = None
        add_entry(f"corpus/{fid}", fid, sp, thumb)

out = ROOT / "playground" / "examples.json"
out.write_text(json.dumps({"examples": entries}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print(f"Wrote {len(entries)} examples to {out}")