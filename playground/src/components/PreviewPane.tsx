import { useEffect, useRef, useState } from "react";
import { Download, ImageDown, Maximize2, Minus, Plus, RotateCcw } from "lucide-react";
import { cn } from "../lib/cn";
import { downloadPng, downloadSvg } from "../lib/download";
import { typesetKaTeX } from "../lib/katex";
import type { PreviewState } from "../types";

type Props = {
  preview: PreviewState;
};

export function PreviewPane({ preview }: Props) {
  const hostRef = useRef<HTMLDivElement>(null);
  const wrapRef = useRef<HTMLDivElement>(null);
  const [zoom, setZoom] = useState(1);

  useEffect(() => {
    const host = hostRef.current;
    if (!host || preview.kind !== "ok") {
      if (host) host.innerHTML = "";
      return;
    }
    host.innerHTML = preview.svg;
    typesetKaTeX(host);
  }, [preview]);

  const svg = preview.kind === "ok" ? preview.svg : "";

  const fit = () => {
    const wrap = wrapRef.current;
    const host = hostRef.current;
    const svgEl = host?.querySelector("svg");
    if (!wrap || !svgEl) return;
    const wb = wrap.clientWidth - 32;
    const hb = wrap.clientHeight - 32;
    const sw = svgEl.viewBox?.baseVal.width || svgEl.clientWidth || 400;
    const sh = svgEl.viewBox?.baseVal.height || svgEl.clientHeight || 300;
    const s = Math.min(wb / sw, hb / sh, 1.5);
    setZoom(Math.max(0.25, s));
  };

  return (
    <div
      className={cn(
        /* column */
        "flex h-full min-h-0 flex-col",
      )}
    >
        <div
          className={cn(
            /* toolbar */
            "flex shrink-0 flex-wrap items-center justify-between gap-2 border-b px-3 py-2",
            "border-[var(--border)]",
          )}
        >
          <span
            className={cn(
              "shrink-0 text-xs font-medium text-[var(--muted)]",
            )}
          >
            미리보기
          </span>
          <div className={cn("flex flex-wrap items-center justify-end gap-1")}>
          <button
            type="button"
            disabled={!svg}
            onClick={() => setZoom((z) => Math.max(0.25, z - 0.15))}
            className={toolbarBtn()}
            aria-label="축소"
          >
            <Minus className="h-3.5 w-3.5" />
          </button>
          <span
            className={cn(
              "min-w-12 text-center font-mono text-[11px] text-[var(--muted)]",
            )}
          >
            {Math.round(zoom * 100)}%
          </span>
          <button
            type="button"
            disabled={!svg}
            onClick={() => setZoom((z) => Math.min(3, z + 0.15))}
            className={toolbarBtn()}
            aria-label="확대"
          >
            <Plus className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            disabled={!svg}
            onClick={fit}
            className={toolbarBtn()}
            aria-label="맞춤"
          >
            <Maximize2 className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            disabled={!svg}
            onClick={() => setZoom(1)}
            className={toolbarBtn()}
            aria-label="100%"
          >
            <RotateCcw className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            disabled={!svg}
            onClick={() => downloadSvg(svg)}
            className={toolbarBtn(true)}
          >
            <Download className="h-3.5 w-3.5" />
            SVG
          </button>
          <button
            type="button"
            disabled={!svg}
            onClick={() => downloadPng(svg)}
            className={toolbarBtn(true)}
          >
            <ImageDown className="h-3.5 w-3.5" />
            PNG
          </button>
        </div>
      </div>
      <div
        ref={wrapRef}
        className={cn(
          /* canvas surround */
          "relative flex min-h-0 flex-1 items-center justify-center overflow-auto p-4",
          "bg-[var(--preview-bg)]",
        )}
      >
        <div
          className={cn(
            /* white figure canvas */
            "flex min-h-[min(70%,420px)] min-w-[min(95%,640px)] items-center justify-center",
            "rounded-lg border border-[var(--border)] bg-[var(--preview-canvas)] p-6 shadow-sm",
          )}
        >
          <PreviewBody preview={preview} hostRef={hostRef} zoom={zoom} />
        </div>
      </div>
    </div>
  );
}

function PreviewBody({
  preview,
  hostRef,
  zoom,
}: {
  preview: PreviewState;
  hostRef: React.RefObject<HTMLDivElement | null>;
  zoom: number;
}) {
  if (preview.kind === "idle") {
    return (
      <p className={cn("text-center text-sm text-[var(--muted)]")}>
        소스를 입력하거나 예제를 선택하세요
      </p>
    );
  }
  if (preview.kind === "loading") {
    return (
      <div className={cn("flex flex-col items-center gap-2 text-[var(--muted)]")}>
        <span
          className={cn(
            "h-8 w-8 animate-spin rounded-full border-2 border-[var(--border)]",
            "border-t-[var(--accent)]",
          )}
        />
        <p className={cn("text-sm")}>{preview.message}</p>
      </div>
    );
  }
  if (preview.kind === "error") {
    return (
      <pre
        className={cn(
          "max-w-full whitespace-pre-wrap rounded-lg border p-4 font-mono text-xs",
          "border-red-500/30 bg-red-500/5 text-red-400",
        )}
      >
        {preview.message}
      </pre>
    );
  }
  return (
    <div
      ref={hostRef}
      className={cn(
        "preview-host origin-center transition-transform duration-150",
      )}
      style={{ transform: `scale(${zoom})` }}
    />
  );
}

function toolbarBtn(wide = false) {
  return cn(
    /* icon / chip button */
    "inline-flex items-center gap-1 rounded-md border px-2 py-1.5 text-[11px]",
    "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--fg)]",
    "transition-colors hover:border-[var(--border-hover)]",
    "disabled:pointer-events-none disabled:opacity-40",
    wide && "px-2.5 font-medium",
  );
}
