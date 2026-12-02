import katex from "katex";

export function typesetKaTeX(root: HTMLElement) {
  root.querySelectorAll("[data-katex]").forEach((el) => {
    const node = el as HTMLElement;
    const tex = node.getAttribute("data-katex");
    if (!tex || node.dataset.katexDone) return;
    try {
      katex.render(tex, node, { throwOnError: false, displayMode: false });
      node.dataset.katexDone = "1";
    } catch {
      node.textContent = tex;
    }
  });
}