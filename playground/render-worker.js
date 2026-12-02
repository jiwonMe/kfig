import init, { render } from "./wasm/kfig_wasm.js";

let wasmReady = false;

async function ensureWasm(wasmUrl) {
  if (wasmReady) return;
  await init({ module_or_path: wasmUrl });
  wasmReady = true;
}

self.onmessage = async (ev) => {
  const msg = ev.data;
  try {
    if (msg.type === "init") {
      await ensureWasm(msg.wasmUrl);
      self.postMessage({ type: "ready" });
      return;
    }
    if (msg.type === "render") {
      if (!wasmReady) {
        await ensureWasm(msg.wasmUrl);
      }
      const raw = render(msg.source);
      self.postMessage({ type: "result", id: msg.id, raw });
      return;
    }
  } catch (e) {
    self.postMessage({
      type: "error",
      id: msg.id,
      error: e instanceof Error ? e.message : String(e),
    });
  }
};