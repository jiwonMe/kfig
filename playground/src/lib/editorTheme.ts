import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { tags } from "@lezer/highlight";
import type { Theme } from "./theme";

const darkHighlight = HighlightStyle.define([
  { tag: tags.number, color: "#f0a070" },
  { tag: tags.string, color: "#8fd98f" },
  { tag: tags.variableName, color: "#c4b5fd" },
  { tag: tags.operator, color: "#94a3b8" },
]);

const lightHighlight = HighlightStyle.define([
  { tag: tags.number, color: "#c2410c" },
  { tag: tags.string, color: "#15803d" },
  { tag: tags.variableName, color: "#6d28d9" },
  { tag: tags.operator, color: "#475569" },
]);

export function kfigSyntaxExt(theme: Theme) {
  return syntaxHighlighting(theme === "dark" ? darkHighlight : lightHighlight);
}