import { useEffect, useMemo, useState } from "react";
import { Command } from "cmdk";
import { FileCode2 } from "lucide-react";
import { cn } from "../lib/cn";
import { thumbUrl } from "../lib/examples";
import type { ExampleEntry } from "../types";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  examples: ExampleEntry[];
  onPick: (ex: ExampleEntry) => void;
};

export function CommandPalette({ open, onOpenChange, examples, onPick }: Props) {
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (!open) setQuery("");
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onOpenChange(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onOpenChange]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return examples.slice(0, 40);
    return examples.filter((ex) => ex.title.toLowerCase().includes(q)).slice(0, 60);
  }, [examples, query]);

  if (!open) return null;

  return (
    <div
      className={cn(
        /* overlay */
        "fixed inset-0 z-50 flex items-start justify-center bg-black/50 px-3 pt-[12vh] backdrop-blur-sm",
      )}
      onClick={() => onOpenChange(false)}
    >
      <Command
        className={cn(
          /* palette */
          "w-full max-w-lg overflow-hidden rounded-xl border shadow-2xl",
          "border-[var(--border)] bg-[var(--bg-elevated)]",
        )}
        onClick={(e: React.MouseEvent) => e.stopPropagation()}
        label="예제 검색"
      >
        <Command.Input
          value={query}
          onValueChange={setQuery}
          placeholder="예제 이름 검색…"
          className={cn(
            /* search input */
            "w-full border-b bg-transparent px-4 py-3 text-sm outline-none",
            "border-[var(--border)] text-[var(--fg)] placeholder:text-[var(--muted)]",
          )}
        />
        <Command.List
          className={cn(
            /* results */
            "max-h-[min(50vh,400px)] overflow-y-auto p-1",
          )}
        >
          <Command.Empty
            className={cn("py-8 text-center text-sm text-[var(--muted)]")}
          >
            검색 결과 없음
          </Command.Empty>
          {filtered.map((ex) => (
            <Command.Item
              key={ex.id}
              value={ex.title}
              onSelect={() => {
                onPick(ex);
                onOpenChange(false);
              }}
              className={cn(
                /* row */
                "flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-sm",
                "text-[var(--fg)] aria-selected:bg-[var(--accent-soft)]",
              )}
            >
              <ExampleThumb ex={ex} />
              <span className={cn("min-w-0 flex-1 truncate")}>{ex.title}</span>
              <FileCode2 className={cn("h-4 w-4 shrink-0 text-[var(--muted)]")} />
            </Command.Item>
          ))}
        </Command.List>
      </Command>
    </div>
  );
}

function ExampleThumb({ ex }: { ex: ExampleEntry }) {
  const src = thumbUrl(ex.thumbnail);
  if (!src) {
    return (
      <span
        className={cn(
          "block h-9 w-12 shrink-0 rounded border",
          "border-[var(--border)] bg-[var(--bg)]",
        )}
      />
    );
  }
  return (
    <img
      src={src}
      alt=""
      loading="lazy"
      className={cn(
        "h-9 w-12 shrink-0 rounded border object-cover",
        "border-[var(--border)]",
      )}
    />
  );
}
