import { compileKfigInPyodide, ensurePyodideKfig } from "./pyodideKfig";
import { renderPenrosePayload, type PenrosePayload } from "./penroseRender";

export type HarnessRenderResult =
  | { ok: true; svg: string }
  | { ok: false; error: string; stage?: string };

export async function harnessRenderSource(source: string, seed = 0): Promise<HarnessRenderResult> {
  const pyodide = await ensurePyodideKfig();
  const raw = (await compileKfigInPyodide(pyodide, source, seed)) as Record<string, unknown>;
  if (!raw?.ok) {
    return {
      ok: false,
      error: typeof raw.error === "string" ? raw.error : "compile/solve failed",
      stage: typeof raw.stage === "string" ? raw.stage : undefined,
    };
  }
  const penrose = raw.penrose as PenrosePayload;
  const svg = await renderPenrosePayload(penrose);
  return { ok: true, svg };
}

declare global {
  interface Window {
    __KFIG_BOOT?: Promise<void>;
    __KFIG_READY?: Promise<void>;
    __KFIG_RENDER?: (source: string, seed?: number) => Promise<HarnessRenderResult>;
  }
}

export function installHarnessApi() {
  if (typeof window === "undefined") return;
  if (new URLSearchParams(window.location.search).get("harness") !== "1") return;
  window.__KFIG_READY = ensurePyodideKfig().then(() => undefined);
  window.__KFIG_RENDER = (source, seed) => harnessRenderSource(source, seed ?? 0);
}