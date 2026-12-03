import { useCallback, useEffect, useRef, useState } from "react";
import type { PreviewState, RenderEngine, RenderResult, WorkerIn, WorkerOut } from "../types";

const DEBOUNCE_MS = 400;

export function useRenderWorker(source: string, enabled: boolean, engine: RenderEngine) {
  const [preview, setPreview] = useState<PreviewState>({ kind: "idle" });
  const [status, setStatus] = useState("");
  const workerRef = useRef<Worker | null>(null);
  const reqRef = useRef(0);
  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const engineRef = useRef(engine);
  engineRef.current = engine;

  useEffect(() => {
    const url =
      engine === "python"
        ? new URL("../workers/pythonRenderWorker.ts", import.meta.url)
        : new URL("../workers/renderWorker.ts", import.meta.url);
    const worker = new Worker(url, { type: "module" });
    workerRef.current = worker;
    setStatus(engine === "python" ? "Python+Penrose 초기화…" : "WASM 로딩 중…");
    setPreview({ kind: "loading", message: "엔진 준비 중…" });
    worker.onmessage = (ev: MessageEvent<WorkerOut>) => {
      const msg = ev.data;
      if (msg.type === "status") setStatus(msg.message);
      if (msg.type === "ready") {
        setStatus(engineRef.current === "python" ? "Python+Penrose 준비됨" : "WASM 준비됨");
      }
      if (msg.type === "result") {
        if (msg.requestId !== reqRef.current) return;
        const data = msg.data as RenderResult;
        if (data.ok) {
          setPreview({ kind: "ok", svg: data.svg });
          setStatus("ok");
        } else {
          setPreview({ kind: "error", message: data.error || "렌더 실패" });
          setStatus(data.error || "렌더 실패");
        }
      }
      if (msg.type === "error" && msg.requestId === reqRef.current) {
        setPreview({ kind: "error", message: msg.error });
        setStatus(msg.error);
      }
    };
    return () => {
      worker.terminate();
      workerRef.current = null;
    };
  }, [engine]);

  const flushRender = useCallback(() => {
    const worker = workerRef.current;
    if (!worker || !enabled) return;
    const prev = reqRef.current;
    worker.postMessage({ type: "cancel", requestId: prev } satisfies WorkerIn);
    reqRef.current += 1;
    const id = reqRef.current;
    setPreview({ kind: "loading", message: "렌더링 중…" });
    worker.postMessage({ type: "render", source, requestId: id, seed: 0 } satisfies WorkerIn);
  }, [source, enabled]);

  useEffect(() => {
    if (!enabled) return;
    if (debounceRef.current) clearTimeout(debounceRef.current);
    debounceRef.current = setTimeout(flushRender, DEBOUNCE_MS);
    return () => {
      if (debounceRef.current) clearTimeout(debounceRef.current);
    };
  }, [source, enabled, flushRender]);

  const renderNow = useCallback(() => {
    if (debounceRef.current) clearTimeout(debounceRef.current);
    flushRender();
  }, [flushRender]);

  return { preview, status, renderNow, setPreview, engine };
}