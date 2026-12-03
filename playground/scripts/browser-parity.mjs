#!/usr/bin/env node
/**
 * Headless browser parity: Pyodide Python compile + @penrose/core, vs corpus python.png.
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pixelmatch from "pixelmatch";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import { spawnSync } from "node:child_process";

const playgroundDir = path.resolve(fileURLToPath(new URL("..", import.meta.url)));
const repo = path.resolve(playgroundDir, "..");
const outDir = path.join(repo, "corpus", "browser-renders");
let figures = JSON.parse(fs.readFileSync(path.join(repo, "corpus", "figures.json"), "utf8")).filter(
  (f) => f.id && !String(f.id).includes("qNone"),
);
const onlyIds = process.env.PARITY_ONLY?.split(",").map((s) => s.trim()).filter(Boolean);
if (onlyIds?.length) figures = figures.filter((f) => onlyIds.includes(f.id));
const skipIds = new Set(process.env.PARITY_SKIP?.split(",").map((s) => s.trim()).filter(Boolean) ?? []);
if (skipIds.size) figures = figures.filter((f) => !skipIds.has(f.id));

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function ensureBuild() {
  if (process.env.SKIP_BUILD === "1") return;
  const child = spawn("npm", ["run", "build"], { cwd: playgroundDir, stdio: "inherit" });
  const code = await new Promise((res) => child.on("close", res));
  if (code !== 0) process.exit(code ?? 1);
}

async function waitForHttp(url, tries = 90) {
  for (let i = 0; i < tries; i++) {
    try {
      const r = await fetch(url);
      if (r.ok || r.status === 404) return;
    } catch {
      /* retry */
    }
    await sleep(1000);
  }
  throw new Error(`preview did not start: ${url}`);
}

async function startPreview() {
  const child = spawn("npx", ["vite", "preview", "--port", "4173", "--host", "127.0.0.1"], {
    cwd: playgroundDir,
    stdio: "ignore",
    env: { ...process.env },
  });
  await waitForHttp("http://127.0.0.1:4173/kfig/");
  return child;
}

function loadPng(file) {
  return PNG.sync.read(fs.readFileSync(file));
}

const svg2png = path.join(repo, "tools", "svg2png.mjs");
const trimPy = path.join(repo, "tools", "trim.py");

function cliSvgToPng(svgFile, pngFile) {
  const env = { ...process.env, RESVG_ZOOM: process.env.RESVG_ZOOM || "2" };
  const r1 = spawnSync("node", [svg2png, svgFile, pngFile], { env, encoding: "utf8" });
  if (r1.status !== 0) {
    throw new Error(`svg2png: ${r1.stderr || r1.stdout || r1.status}`);
  }
  spawnSync("python3", [trimPy, pngFile], { env, encoding: "utf8" });
  return loadPng(pngFile);
}

async function diffPng(a, b) {
  const w = Math.min(a.width, b.width);
  const h = Math.min(a.height, b.height);
  const aa = new PNG({ width: w, height: h });
  const bb = new PNG({ width: w, height: h });
  PNG.bitblt(a, aa, 0, 0, w, h, 0, 0);
  PNG.bitblt(b, bb, 0, 0, w, h, 0, 0);
  const diff = new PNG({ width: w, height: h });
  const n = pixelmatch(aa.data, bb.data, diff.data, w, h, { threshold: 0.1 });
  return { diffPixels: n, totalPixels: w * h, ratio: n / (w * h) };
}

async function main() {
  await ensureBuild();
  const preview = await startPreview();
  const base = "http://127.0.0.1:4173/kfig/?harness=1";
  fs.mkdirSync(outDir, { recursive: true });
  const browser = await chromium.launch({ headless: true });
  let page = await browser.newPage();
  page.setDefaultTimeout(600_000);
  async function bootPage() {
    page.setDefaultTimeout(600_000);
    await page.goto(base, { waitUntil: "domcontentloaded", timeout: 900_000 });
    await waitHarnessReady();
  }
  await bootPage();
  async function waitHarnessReady() {
    await page.waitForFunction(
      async () => {
        if (window.__KFIG_BOOT) await window.__KFIG_BOOT;
        if (window.__KFIG_READY) await window.__KFIG_READY;
        return typeof window.__KFIG_RENDER === "function";
      },
      null,
      { timeout: 900_000 },
    );
  }
  const RENDER_MS = Number(process.env.KFIG_PARITY_RENDER_MS || "900000");

  async function resetPage() {
    try {
      await page.close();
    } catch {
      /* ignore */
    }
    page = await browser.newPage();
    await bootPage();
  }

  async function withReload(runOnce, retriesLeft = 1) {
    try {
      return await Promise.race([
        runOnce(),
        sleep(RENDER_MS).then(() => {
          throw new Error("render timeout");
        }),
      ]);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (!/fatally failed|Pyodide|timeout|TopologyException|CppException|__KFIG_RENDER|Execution context|Not attached/i.test(msg)) {
        throw e;
      }
      if (retriesLeft <= 0) throw e;
      await resetPage();
      return withReload(runOnce, retriesLeft - 1);
    }
  }

  async function renderSpec(spec) {
    const run = () => page.evaluate(async ({ s }) => window.__KFIG_RENDER(s, 0), { s: spec });
    return withReload(run);
  }

  const rows = [];
  let renderOk = 0;
  const t0 = Date.now();

  for (const fig of figures) {
    const fid = fig.id;
    const specPath = path.join(repo, "corpus", "figures", fid, "spec.kfig");
    const refPng = path.join(repo, "corpus", "figures", fid, "python.png");
    const entry = { fid, render_ok: false, solve_ok: false, diff_pixels: null, diff_ratio: null, error: null };
    try {
      if (!fs.existsSync(specPath)) {
        entry.error = "missing spec.kfig";
        rows.push(entry);
        console.log(`SKIP ${fid}: no spec`);
        continue;
      }
      const spec = fs.readFileSync(specPath, "utf8");
      const result = await renderSpec(spec);
      if (!result?.ok) {
        entry.error = result?.error || "render failed";
        rows.push(entry);
        console.log(`FAIL ${fid}: ${entry.error}`);
        continue;
      }
      entry.solve_ok = true;
      entry.render_ok = true;
      renderOk += 1;
      const svgOut = path.join(outDir, `${fid}.svg`);
      const pngOut = path.join(outDir, `${fid}.png`);
      fs.writeFileSync(svgOut, result.svg, "utf8");
      const ref = fs.existsSync(refPng) ? loadPng(refPng) : null;
      const got = cliSvgToPng(svgOut, pngOut);
      if (ref) {
        const d = await diffPng(got, ref);
        entry.diff_pixels = d.diffPixels;
        entry.diff_ratio = Math.round(d.ratio * 1e6) / 1e6;
      }
      rows.push(entry);
      console.log(`OK ${fid} diff=${entry.diff_ratio ?? "n/a"}`);
    } catch (e) {
      entry.error = e instanceof Error ? e.message : String(e);
      rows.push(entry);
      console.log(`ERR ${fid}: ${entry.error}`);
    }
  }

  await browser.close();
  preview.kill("SIGTERM");
  const skipRows = [...skipIds].map((fid) => ({
    fid,
    render_ok: false,
    solve_ok: false,
    diff_pixels: null,
    diff_ratio: null,
    error: "skipped by PARITY_SKIP",
  }));
  const status = {
    generated_at: new Date().toISOString(),
    engine: "python-penrose-browser",
    seed: 0,
    variation: "kfig",
    total: rows.length + skipRows.length,
    render_ok: renderOk,
    elapsed_s: Math.round((Date.now() - t0) / 1000),
    figures: [...rows, ...skipRows],
    skipped: [...skipIds],
  };
  fs.writeFileSync(path.join(outDir, "status.json"), JSON.stringify(status, null, 2));
  console.log(`Done render_ok=${renderOk}/${figures.length}`);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});