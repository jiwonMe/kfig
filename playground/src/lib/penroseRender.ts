import { compile, optimize, showError, toSVG } from "@penrose/core/bundle";

export type PlainLabel = {
  tex: string;
  x: number;
  y: number;
  fs: number;
  color: string;
};

export type PenrosePayload = {
  domain: string;
  substance: string;
  style: string;
  variation: string;
  plain: PlainLabel[];
  canvasWidth: number;
  canvasHeight: number;
};

function escapeXml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export function injectPlainText(svg: string, plain: PlainLabel[], w: number, h: number): string {
  if (!plain.length) return svg;
  const els = plain.map(
    (p) =>
      `<text x="${w / 2 + p.x}" y="${h / 2 - p.y + p.fs * 0.36}" font-family="SM3SSMyungJo, SM SMyungJo Std, NanumMyeongjo, Noto Serif CJK KR, serif" ` +
      `font-size="${p.fs}" fill="${escapeXml(p.color)}" text-anchor="middle">${escapeXml(p.tex)}</text>`,
  );
  const i = svg.lastIndexOf("</svg>");
  if (i < 0) return svg;
  return svg.slice(0, i) + els.join("\n") + svg.slice(i);
}

export async function renderPenrosePayload(payload: PenrosePayload): Promise<string> {
  const prog = {
    domain: payload.domain,
    substance: payload.substance,
    style: payload.style,
    variation: payload.variation || "kfig",
  };
  const compiled = await compile(prog);
  if (compiled.isErr()) {
    throw new Error(showError(compiled.error));
  }
  const optimized = optimize(compiled.value);
  if (optimized.isErr()) {
    throw new Error(showError(optimized.error));
  }
  const el = await toSVG(optimized.value, async () => undefined, "", false);
  let svg = new XMLSerializer().serializeToString(el);
  svg = injectPlainText(svg, payload.plain, payload.canvasWidth, payload.canvasHeight);
  return svg;
}