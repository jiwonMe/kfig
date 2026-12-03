"""Browser / Pyodide entry: compile, solve, emit Penrose payload (no filesystem or subprocess)."""
from __future__ import annotations

from .cli import diagnose
from .errors import KFigError
from .model import build
from .render import build_scene_package


def compile_and_solve(text: str, seed: int = 0) -> dict:
    import os

    from . import runtime

    runtime.PYODIDE = True
    os.environ["KFIG_PYODIDE"] = "1"
    try:
        panels = build(text)
        for p in panels:
            p.solve(seed=seed)
    except KFigError as e:
        return {"ok": False, "stage": "compile", "error": e.format()}
    except Exception as e:
        return {"ok": False, "stage": "compile", "error": str(e)}
    errs, notes = diagnose(panels)
    if errs:
        return {
            "ok": False,
            "stage": "solve",
            "error": "; ".join(errs),
            "notes": notes,
        }
    try:
        penrose = build_scene_package(panels)
        return {"ok": True, "penrose": penrose, "notes": notes}
    except KFigError as e:
        return {"ok": False, "stage": "render", "error": e.format(), "notes": notes}
    except Exception as e:
        return {"ok": False, "stage": "render", "error": str(e), "notes": notes}


def compile_and_solve_json(text: str, seed: int = 0) -> str:
    import json
    return json.dumps(compile_and_solve(text, seed=seed), ensure_ascii=False)