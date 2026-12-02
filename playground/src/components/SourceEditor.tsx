import CodeMirror from "@uiw/react-codemirror";
import { EditorView } from "@codemirror/view";
import { kfigLanguage } from "../lib/kfigLanguage";
import { kfigSyntaxExt } from "../lib/editorTheme";
import { cn } from "../lib/cn";
import { useTheme } from "../lib/theme";

type Props = {
  value: string;
  onChange: (v: string) => void;
};

export function SourceEditor({ value, onChange }: Props) {
  const { theme } = useTheme();
  const isDark = theme === "dark";

  const extensions = [
    kfigLanguage,
    kfigSyntaxExt(theme),
    EditorView.theme({
      "&": {
        height: "100%",
        fontSize: "13px",
        fontFamily: "var(--font-mono)",
      },
      ".cm-scroller": { overflow: "auto" },
      ".cm-content": { padding: "16px 0" },
      ".cm-gutters": {
        backgroundColor: "transparent",
        border: "none",
        color: isDark ? "#525252" : "#a3a3a3",
      },
      "&.cm-focused .cm-cursor": {
        borderLeftColor: isDark ? "#fafafa" : "#0a0a0a",
      },
      ".cm-activeLine": {
        backgroundColor: isDark ? "rgba(255,255,255,0.03)" : "rgba(0,0,0,0.02)",
      },
    }),
    EditorView.lineWrapping,
  ];

  return (
    <div
      className={cn(
        /* editor shell */
        "flex h-full min-h-0 flex-1 flex-col overflow-hidden",
      )}
    >
      <CodeMirror
        value={value}
        height="100%"
        className={cn("h-full min-h-0 flex-1")}
        basicSetup={{
          lineNumbers: true,
          foldGutter: false,
          highlightActiveLine: true,
          bracketMatching: true,
        }}
        theme={isDark ? "dark" : "light"}
        extensions={extensions}
        onChange={(v) => onChange(v)}
      />
    </div>
  );
}