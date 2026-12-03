import { compileKfigInPyodide, ensurePyodideKfig } from "../lib/pyodideKfig";
import { renderPenrosePayload, type PenrosePayload } from "../lib/penroseRender";
import type { RenderResult, WorkerIn, WorkerOut } from "../types";

let activeId = 0;

function post(msg: WorkerOut) {
  self.postMessage(msg);
}

async function runRender(source: string, requestId: number, seed: number) {
  try {
    const pyodide = await ensurePyodideKfig((message) => {
      post({ type: "status", message });
    });
    if (requestId !== activeId) return;
    post({ type: "status", message: "Python 컴파일 · 솔브…" });
    const raw = (await compileKfigInPyodide(pyodide, source, seed)) as Record<string, unknown>;
    if (requestId !== activeId) return;
    if (!raw?.ok) {
      const err =
        typeof raw.error === "string"
          ? raw.error
          : typeof raw.stage === "string"
            ? `stage ${raw.stage}`
            : "Python 렌더 실패";
      post({ type: "result", data: { ok: false, error: err }, requestId });
      return;
    }
    post({ type: "status", message: "Penrose 렌더링…" });
    const penrose = raw.penrose as PenrosePayload;
    const svg = await renderPenrosePayload(penrose);
    if (requestId !== activeId) return;
    const data: RenderResult = { ok: true, svg };
    post({ type: "result", data, requestId });
  } catch (e) {
    if (requestId !== activeId) return;
    post({
      type: "error",
      error: e instanceof Error ? e.message : String(e),
      requestId,
    });
  }
}

void ensurePyodideKfig((message) => post({ type: "status", message })).then(() =>
  post({ type: "ready" }),
);

self.onmessage = (ev: MessageEvent<WorkerIn>) => {
  const msg = ev.data;
  if (msg.type === "cancel") {
    if (msg.requestId === activeId) activeId += 1;
    return;
  }
  if (msg.type === "render") {
    activeId = msg.requestId;
    void runRender(msg.source, msg.requestId, msg.seed ?? 0);
  }
};