import { highlightKfigSource } from "./kfig-highlight.js";

export function createKfigEditor(parent, initialDoc, onDocChange) {
  const root = document.createElement("div");
  root.className = "hl-editor";

  const backdrop = document.createElement("pre");
  backdrop.className = "hl-backdrop";
  backdrop.setAttribute("aria-hidden", "true");
  const code = document.createElement("code");
  backdrop.appendChild(code);

  const textarea = document.createElement("textarea");
  textarea.className = "hl-input";
  textarea.spellcheck = false;
  textarea.value = initialDoc;
  textarea.setAttribute("aria-label", "KFig source");

  const syncHighlight = () => {
    const v = textarea.value;
    code.innerHTML = `${highlightKfigSource(v)}\n`;
  };

  const syncScroll = () => {
    backdrop.scrollTop = textarea.scrollTop;
    backdrop.scrollLeft = textarea.scrollLeft;
  };

  textarea.addEventListener("input", () => {
    syncHighlight();
    onDocChange(textarea.value);
  });
  textarea.addEventListener("scroll", syncScroll);

  root.appendChild(backdrop);
  root.appendChild(textarea);
  parent.appendChild(root);
  syncHighlight();

  return { root, textarea, syncHighlight };
}

export function setEditorDoc(view, text) {
  view.textarea.value = text;
  view.syncHighlight();
}

export function getEditorText(view) {
  return view.textarea.value;
}