import { Github, Moon, Sun } from "lucide-react";
import { cn } from "../lib/cn";
import { useTheme } from "../lib/theme";
import type { RenderEngine } from "../types";

type Props = {
  status: string;
  statusError: boolean;
  engine: RenderEngine;
  onEngineChange: (e: RenderEngine) => void;
  onOpenCommand: () => void;
};

export function TopBar({ status, statusError, engine, onEngineChange, onOpenCommand }: Props) {
  const { theme, toggle } = useTheme();
  return (
    <header
      className={cn(
        /* sticky top chrome */
        "sticky top-0 z-30 flex h-12 shrink-0 items-center gap-3 border-b px-3 sm:px-4",
        /* surface */
        "border-[var(--border)] bg-[var(--bg)]/90 backdrop-blur-md",
      )}
    >
      <div className={cn("flex min-w-0 flex-1 items-center gap-2 sm:gap-3")}>
        <div
          className={cn(
            /* logo mark */
            "flex h-7 w-7 items-center justify-center rounded-md border text-xs font-semibold",
            "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--accent)]",
          )}
        >
          KF
        </div>
        <div className={cn("min-w-0")}>
          <h1
            className={cn(
              /* title */
              "truncate text-sm font-semibold tracking-tight text-[var(--fg)]",
            )}
          >
            KFig Playground
          </h1>
          <p
            className={cn(
              /* subtitle hidden on narrow */
              "hidden truncate text-xs text-[var(--muted)] sm:block",
            )}
          >
            KICE-style figures — compile, solve, preview
          </p>
        </div>
      </div>
      <select
        value={engine}
        onChange={(e) => onEngineChange(e.target.value as RenderEngine)}
        aria-label="렌더 엔진"
        className={cn(
          "max-w-[9.5rem] truncate rounded-md border px-2 py-1.5 text-[11px] font-medium",
          "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--fg)]",
        )}
      >
        <option value="python">Python+Penrose</option>
        <option value="rust">Rust WASM</option>
      </select>
      <button
        type="button"
        onClick={onOpenCommand}
        className={cn(
          /* cmd-k hint */
          "hidden items-center gap-2 rounded-md border px-2.5 py-1.5 text-xs sm:flex",
          "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--muted)]",
          "transition-colors hover:border-[var(--border-hover)] hover:text-[var(--fg)]",
        )}
      >
        <span>예제 검색</span>
        <kbd
          className={cn(
            "rounded border px-1 font-mono text-[10px]",
            "border-[var(--border)] bg-[var(--bg)]",
          )}
        >
          ⌘K
        </kbd>
      </button>
      <span
        className={cn(
          /* status pill */
          "max-w-[40vw] truncate rounded-full border px-2.5 py-1 font-mono text-[11px] sm:max-w-xs",
          statusError
            ? "border-red-500/30 bg-red-500/10 text-red-400"
            : "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--muted)]",
        )}
        role="status"
        aria-live="polite"
      >
        {status || "대기"}
      </span>
      <button
        type="button"
        onClick={toggle}
        aria-label={theme === "dark" ? "라이트 모드" : "다크 모드"}
        className={cn(
          /* theme toggle */
          "rounded-md border p-2 transition-colors",
          "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--muted)]",
          "hover:border-[var(--border-hover)] hover:text-[var(--fg)]",
        )}
      >
        {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
      </button>
      <a
        href="https://github.com/jiwonMe/kfig"
        target="_blank"
        rel="noopener noreferrer"
        className={cn(
          /* github link */
          "rounded-md border p-2 transition-colors",
          "border-[var(--border)] bg-[var(--bg-elevated)] text-[var(--muted)]",
          "hover:border-[var(--border-hover)] hover:text-[var(--fg)]",
        )}
        aria-label="GitHub"
      >
        <Github className="h-4 w-4" />
      </a>
    </header>
  );
}