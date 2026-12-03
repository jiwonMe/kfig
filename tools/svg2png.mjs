#!/usr/bin/env node
/**
 * SVG → PNG (resvg zoom 2, system fonts — matches penrose-kice tools/svg2png.mjs).
 * Usage: node svg2png.mjs in.svg out.png
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const [svgPath, pngPath] = process.argv.slice(2);
if (!svgPath || !pngPath) {
  console.error("usage: svg2png.mjs in.svg out.png");
  process.exit(1);
}

const zoom = Number(process.env.RESVG_ZOOM || "2");
const root = path.resolve(fileURLToPath(new URL(".", import.meta.url)), "..");
const resvgPath = path.join(root, "playground", "node_modules", "@resvg", "resvg-js", "index.js");
let resvg;
try {
  resvg = await import(resvgPath);
} catch {
  resvg = await import("@resvg/resvg-js");
}

const svg = fs.readFileSync(svgPath);
const r = new resvg.Resvg(svg, {
  fitTo: { mode: "zoom", value: zoom },
  background: "white",
  font: { loadSystemFonts: true },
});
const rendered = r.render();
fs.writeFileSync(pngPath, rendered.asPng());