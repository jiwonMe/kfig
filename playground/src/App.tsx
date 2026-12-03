import { useCallback, useEffect, useState } from "react";
import { Panel, PanelGroup, PanelResizeHandle } from "react-resizable-panels";
import { TopBar } from "./components/TopBar";
import { SourceEditor } from "./components/SourceEditor";
import { PreviewPane } from "./components/PreviewPane";
import { CommandPalette } from "./components/CommandPalette";
import { fetchManifest, loadExampleSource } from "./lib/examples";
import { useRenderWorker } from "./hooks/useRenderWorker";
import { cn } from "./lib/cn";
import type { ExampleEntry, RenderEngine } from "./types";
import "katex/dist/katex.min.css";

const DEFAULT_SOURCE = `# Python 컴파일러 + Penrose (기본 엔진)
figure
segment(A, B)
segment(B, C)
segment(C, A)
`;

export default function App() {
  const [source, setSource] = useState(DEFAULT_SOURCE);
  const [examples, setExamples] = useState<ExampleEntry[]>([]);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [hydrated, setHydrated] = useState(false);
  const [engine, setEngine] = useState<RenderEngine>("python");
  const { preview, status, renderNow } = useRenderWorker(source, hydrated, engine);

  const statusError =
    preview.kind === "error" ||
    (status.length > 0 && status !== "ok" && !status.includes("…"));

  useEffect(() => {
    void (async () => {
      try {
        const manifest = await fetchManifest();
        setExamples(manifest.examples);
        const first = manifest.examples[0];
        if (first) {
          const text = await loadExampleSource(first.path);
          setSource(text);
        }
      } catch {
        /* keep default source */
      } finally {
        setHydrated(true);
      }
    })();
  }, []);

  const pickExample = useCallback(async (ex: ExampleEntry) => {
    try {
      const text = await loadExampleSource(ex.path);
      setSource(text);
    } catch (e) {
      setSource(`// ${e instanceof Error ? e.message : String(e)}`);
    }
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((o) => !o);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div
      className={cn(
        /* page */
        "flex h-[100dvh] flex-col",
        "bg-[var(--bg)] text-[var(--fg)]",
      )}
    >
      <TopBar
        status={status}
        statusError={statusError}
        engine={engine}
        onEngineChange={setEngine}
        onOpenCommand={() => setPaletteOpen(true)}
      />
      <div className={cn("min-h-0 flex-1 flex-col md:flex md:flex-row")}>
        <PanelGroup direction="horizontal" className={cn("hidden min-h-0 flex-1 md:flex")}>
          <Panel defaultSize={48} minSize={28}>
            <div
              className={cn(
                /* editor pane */
                "flex h-full min-h-0 flex-col border-r",
                "border-[var(--border)]",
              )}
            >
              <div
                className={cn(
                  "flex shrink-0 items-center justify-between border-b px-3 py-2",
                  "border-[var(--border)]",
                )}
              >
                <span className={cn("text-xs font-medium text-[var(--muted)]")}>
                  소스 (.kfig)
                </span>
                <button
                  type="button"
                  onClick={renderNow}
                  className={cn(
                    "rounded-md border px-2.5 py-1 text-[11px] font-medium",
                    "border-[var(--border)] bg-[var(--accent)] text-white",
                    "hover:opacity-90",
                  )}
                >
                  렌더
                </button>
              </div>
              <div className={cn("min-h-0 flex-1")}>
                <SourceEditor value={source} onChange={setSource} />
              </div>
            </div>
          </Panel>
          <PanelResizeHandle
            className={cn(
              /* resize handle */
              "w-px bg-[var(--border)] transition-colors",
              "hover:w-1 hover:bg-[var(--accent)] data-[resize-handle-active]:bg-[var(--accent)]",
            )}
          />
          <Panel defaultSize={52} minSize={32}>
            <PreviewPane preview={preview} />
          </Panel>
        </PanelGroup>
        <div className={cn("flex min-h-0 flex-1 flex-col md:hidden")}>
          <div
            className={cn(
              "flex min-h-[42vh] flex-1 flex-col border-b",
              "border-[var(--border)]",
            )}
          >
            <div className={cn("min-h-0 flex-1")}>
              <SourceEditor value={source} onChange={setSource} />
            </div>
          </div>
          <div className={cn("min-h-[38vh] flex-1")}>
            <PreviewPane preview={preview} />
          </div>
        </div>
      </div>
      <CommandPalette
        open={paletteOpen}
        onOpenChange={setPaletteOpen}
        examples={examples}
        onPick={(ex) => void pickExample(ex)}
      />
    </div>
  );
}