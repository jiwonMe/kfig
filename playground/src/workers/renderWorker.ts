import init, { render } from "@wasm/kfig_wasm.js";
import wasmUrl from "@wasm/kfig_wasm_bg.wasm?url";
import type { RenderResult, WorkerIn, WorkerOut } from "../types";

let wasmReady: Promise<void> | null = null;
let activeId = 0;

function post(msg: WorkerOut) {
  self.postMessage(msg);
}

async function ensureWasm() {
  if (!wasmReady) {
    post({ type: "status", message: "WASM 로딩 중…" });
    wasmReady = init({ module_or_path: wasmUrl }).then(() => {
      post({ type: "ready" });
    });
  }
  await wasmReady;
}

async function runRender(source: string, requestId: number) {
  await ensureWasm();
  if (requestId !== activeId) return;
  post({ type: "status", message: "렌더링 중…" });
  try {
    const raw = render(source);
    if (requestId !== activeId) return;
    const data = JSON.parse(raw) as RenderResult;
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

self.onmessage = (ev: MessageEvent<WorkerIn>) => {
  const msg = ev.data;
  if (msg.type === "cancel") {
    if (msg.requestId === activeId) activeId += 1;
    return;
  }
  if (msg.type === "render") {
    activeId = msg.requestId;
    void runRender(msg.source, msg.requestId);
  }
};