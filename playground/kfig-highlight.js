import { classifyIdent, stringFlavor } from "./kfig-tokens.js";

function esc(s) {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

const OPS = new Set("<= >= != == .. + - * / ^ = < > ( ) [ ] , : ; | ~ ° ∠ ⟂ ∥".split(/ +/));

function pushSpan(out, cls, text) {
  if (!text) return;
  out.push(`<span class="tok-${cls}">${esc(text)}</span>`);
}

export function highlightKfigSource(source) {
  const lines = source.split("\n");
  const html = [];
  for (const line of lines) {
    html.push(highlightLine(line));
  }
  return html.join("\n");
}

function highlightLine(line) {
  const out = [];
  let i = 0;
  while (i < line.length) {
    const ch = line[i];
    if (ch === " " || ch === "\t") {
      let j = i + 1;
      while (j < line.length && (line[j] === " " || line[j] === "\t")) j += 1;
      out.push(esc(line.slice(i, j)));
      i = j;
      continue;
    }
    if (ch === "#") {
      pushSpan(out, "comment", line.slice(i));
      break;
    }
    if (ch === "\"") {
      let j = i + 1;
      let escaped = false;
      while (j < line.length) {
        const c = line[j];
        if (escaped) {
          escaped = false;
          j += 1;
          continue;
        }
        if (c === "\\") {
          escaped = true;
          j += 1;
          continue;
        }
        if (c === "\"") {
          j += 1;
          break;
        }
        j += 1;
      }
      const raw = line.slice(i, j);
      const cls = stringFlavor(raw) === "tex" ? "tex" : "string";
      pushSpan(out, cls, raw);
      i = j;
      continue;
    }
    if (ch === "." && line[i + 1] === ".") {
      pushSpan(out, "operator", "..");
      i += 2;
      continue;
    }
    const twoOp = ["<=", ">=", "!=", "=="].find((op) => line.startsWith(op, i));
    if (twoOp) {
      pushSpan(out, "operator", twoOp);
      i += twoOp.length;
      continue;
    }
    if (/[0-9.]/.test(ch)) {
      let j = i;
      if (/\d/.test(line[j])) {
        while (j < line.length && /[\d.]/.test(line[j])) j += 1;
      } else if (line[j] === ".") {
        j += 1;
        while (j < line.length && /\d/.test(line[j])) j += 1;
      }
      pushSpan(out, "number", line.slice(i, j));
      i = j;
      continue;
    }
    if (/[A-Za-z_\u0370-\u03ff]/.test(ch)) {
      let j = i + 1;
      while (j < line.length && /[A-Za-z0-9_\u0370-\u03ff']/.test(line[j])) j += 1;
      const word = line.slice(i, j);
      pushSpan(out, classifyIdent(word), word);
      i = j;
      continue;
    }
    if ("\u00b0\u2220\u27c2\u2225".includes(ch)) {
      pushSpan(out, "operator", ch);
      i += 1;
      continue;
    }
    if ("+-*/^=<>(),:;|~[]".includes(ch)) {
      const cls = ch === "(" || ch === ")" ? "paren" : ch === "[" || ch === "]" ? "square" : "operator";
      pushSpan(out, cls, ch);
      i += 1;
      continue;
    }
    pushSpan(out, "identifier", ch);
    i += 1;
  }
  if (!out.length) return "<br>";
  return out.join("");
}