#!/usr/bin/env python3
"""Regenerate playground/examples.json from specs/ and examples/."""
from __future__ import annotations

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[1]
entries: list[dict] = []
for folder in ("specs", "examples"):
    for p in sorted((ROOT / folder).glob("*.kfig")):
        name = p.stem
        thumb = None
        for rel in (f"corpus/crops/{name}.png", f"sheets/{name}.png"):
            if (ROOT / rel).exists():
                thumb = rel
                break
        entries.append(
            {
                "id": f"{folder}/{p.name}",
                "title": p.name,
                "path": f"{folder}/{p.name}",
                "thumbnail": thumb,
            }
        )
out = ROOT / "playground" / "examples.json"
out.write_text(json.dumps({"examples": entries}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print(f"Wrote {len(entries)} examples to {out}")