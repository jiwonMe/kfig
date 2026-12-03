#!/usr/bin/env node
/** Native CLI render for all corpus figures (penrose path); writes status alongside browser parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const repo = path.resolve(fileURLToPath(new URL("..", import.meta.url)));
const nativeScript = path.join(repo, "tools", "native_render.mjs");
const figures = JSON.parse(fs.readFileSync(path.join(repo, "corpus", "figures.json"), "utf8")).filter(
  (f) => f.id && !String(f.id).includes("qNone"),
);
const outDir = path.join(repo, "corpus", "native-cli-renders");
fs.mkdirSync(outDir, { recursive: true });
const rows = [];
let ok = 0;
const t0 = Date.now();
for (const { id: fid } of figures) {
  const spec = path.join(repo, "corpus", "figures", fid, "spec.kfig");
  const png = path.join(outDir, `${fid}.png`);
  const entry = { fid, ok: false, error: null };
  if (!fs.existsSync(spec)) {
    entry.error = "missing spec";
    rows.push(entry);
    continue;
  }
  const r = spawnSync("node", [nativeScript, spec, png], {
    encoding: "utf8",
    maxBuffer: 80 * 1024 * 1024,
    timeout: 600_000,
  });
  if (r.status !== 0) {
    entry.error = (r.stderr || r.stdout || `exit ${r.status}`).trim().slice(0, 500);
    rows.push(entry);
    console.log(`FAIL ${fid}`);
    continue;
  }
  entry.ok = true;
  ok += 1;
  rows.push(entry);
  console.log(`OK ${fid}`);
}
const status = {
  generated_at: new Date().toISOString(),
  engine: "python-penrose-native-cli",
  total: rows.length,
  render_ok: ok,
  elapsed_s: Math.round((Date.now() - t0) / 1000),
  figures: rows,
};
fs.writeFileSync(path.join(outDir, "status.json"), JSON.stringify(status, null, 2));
console.log(`Done native render_ok=${ok}/${figures.length}`);
process.exit(ok === figures.length ? 0 : 1);