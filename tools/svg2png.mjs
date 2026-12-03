#!/usr/bin/env node
/**
 * SVG → PNG via @resvg/resvg-js (default zoom 2, matches kfig CLI pipeline).
 * Usage: node svg2png.mjs in.svg out.png
 */
import fs from "node:fs";

const [svgPath, pngPath] = process.argv.slice(2);
if (!svgPath || !pngPath) {
  console.error("usage: svg2png.mjs in.svg out.png");
  process.exit(1);
}

import path from "node:path";
import { fileURLToPath } from "node:url";

const zoom = Number(process.env.RESVG_ZOOM || "2");
const root = path.resolve(fileURLToPath(new URL(".", import.meta.url)), "..");
const resvgPath = path.join(root, "playground", "node_modules", "@resvg", "resvg-js", "index.js");
let resvg;
try {
  resvg = await import(resvgPath);
} catch (e) {
  try {
    resvg = await import("@resvg/resvg-js");
  } catch (e2) {
    console.error("install @resvg/resvg-js in playground:", e2.message);
    process.exit(1);
  }
}

const svg = fs.readFileSync(svgPath);
const r = new resvg.Resvg(svg, {
  fitTo: { mode: "zoom", value: zoom },
  background: "white",
});
const rendered = r.render();
fs.writeFileSync(pngPath, rendered.asPng());