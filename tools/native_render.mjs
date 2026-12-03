#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
const repo = path.resolve(fileURLToPath(new URL("..", import.meta.url)));
const playground = path.join(repo, "playground");
import { createRequire } from "node:module";
const require = createRequire(path.join(playground, "package.json"));
const { JSDOM } = require("jsdom");
const dom = new JSDOM("<!DOCTYPE html><html><body></body></html>");
globalThis.window = dom.window;
globalThis.document = dom.window.document;
globalThis.XMLSerializer = dom.window.XMLSerializer;

const PY = `
import json, sys
from kfig.model import build
from kfig.render import build_scene_package
spec = sys.argv[1]
panels = build(open(spec, encoding="utf-8").read())
for p in panels:
    p.solve(seed=0)
pkg = build_scene_package(panels)
json.dump(pkg, sys.stdout, ensure_ascii=False)
`;

async function main() {
  const spec = process.argv[2];
  const outPng = process.argv[3];
  if (!spec || !outPng) {
    console.error("usage: native_render.mjs spec.kfig out/python.png");
    process.exit(1);
  }
  const r = spawnSync("python3", ["-c", PY, spec], {
    encoding: "utf8",
    maxBuffer: 40 * 1024 * 1024,
    env: { ...process.env, PYTHONPATH: repo },
  });
  if (r.status !== 0) {
    console.error(r.stderr || r.stdout);
    process.exit(1);
  }
  const payload = JSON.parse(r.stdout);
  const mod = await import(path.join(playground, "node_modules/@penrose/core/dist/bundle/index.js"));
  if (mod.__tla) await mod.__tla;
  const { compile, optimize, showError, toSVG } = mod;
  const compiled = await compile({
    domain: payload.domain,
    substance: payload.substance,
    style: payload.style,
    variation: payload.variation || "kfig",
  });
  if (compiled.isErr()) throw new Error(showError(compiled.error));
  const optimized = optimize(compiled.value);
  if (optimized.isErr()) throw new Error(showError(optimized.error));
  const el = await toSVG(optimized.value, async () => undefined, "", false);
  let svg = new XMLSerializer().serializeToString(el);
  const w = payload.canvasWidth;
  const h = payload.canvasHeight;
  if (payload.plain?.length) {
    const esc = (s) =>
      String(s)
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");
    const els = payload.plain.map(
      (p) =>
        `<text x="${w / 2 + p.x}" y="${h / 2 - p.y + p.fs * 0.36}" font-family="SM3SSMyungJo, SM SMyungJo Std, NanumMyeongjo, Noto Serif CJK KR, serif" ` +
        `font-size="${p.fs}" fill="${esc(p.color)}" text-anchor="middle">${esc(p.tex)}</text>`,
    );
    const i = svg.lastIndexOf("</svg>");
    svg = svg.slice(0, i) + els.join("\n") + svg.slice(i);
  }
  const svgOut = outPng.replace(/\.png$/, ".svg.tmp");
  fs.writeFileSync(svgOut, svg);
  const svg2png = path.join(repo, "tools", "svg2png.mjs");
  const trimPy = path.join(repo, "tools", "trim.py");
  const env = { ...process.env, RESVG_ZOOM: process.env.RESVG_ZOOM || "2" };
  const r1 = spawnSync("node", [svg2png, svgOut, outPng], { env, encoding: "utf8" });
  if (r1.status !== 0) {
    console.error(r1.stderr || r1.stdout);
    process.exit(1);
  }
  spawnSync("python3", [trimPy, outPng], { env, encoding: "utf8" });
  try {
    fs.unlinkSync(svgOut);
  } catch {
    /* ignore */
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});