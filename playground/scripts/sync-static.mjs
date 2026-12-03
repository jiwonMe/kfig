#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(fileURLToPath(new URL("..", import.meta.url)));
const repo = path.resolve(root, "..");
const pub = path.join(root, "public");

function rimraf(dir) {
  fs.rmSync(dir, { recursive: true, force: true });
}

function copyTree(name) {
  const src = path.join(repo, name);
  const dest = path.join(pub, name);
  if (!fs.existsSync(src)) return;
  rimraf(dest);
  fs.cpSync(src, dest, { recursive: true });
}

fs.mkdirSync(pub, { recursive: true });
for (const name of ["specs", "examples", "sheets"]) {
  copyTree(name);
}
const kfigSrc = path.join(repo, "kfig");
const kfigDest = path.join(pub, "kfig");
if (fs.existsSync(kfigSrc)) {
  rimraf(kfigDest);
  fs.mkdirSync(kfigDest, { recursive: true });
  for (const f of fs.readdirSync(kfigSrc)) {
    if (f.endsWith(".py")) {
      fs.copyFileSync(path.join(kfigSrc, f), path.join(kfigDest, f));
    }
  }
}
const figRoot = path.join(repo, "corpus", "figures");
if (fs.existsSync(figRoot)) {
  rimraf(path.join(pub, "corpus", "figures"));
  fs.cpSync(figRoot, path.join(pub, "corpus", "figures"), { recursive: true });
}
const crops = path.join(repo, "corpus", "crops");
if (fs.existsSync(crops)) {
  rimraf(path.join(pub, "corpus"));
  fs.cpSync(crops, path.join(pub, "corpus", "crops"), { recursive: true });
}
const manifest = path.join(root, "examples.json");
if (fs.existsSync(manifest)) {
  fs.copyFileSync(manifest, path.join(pub, "examples.json"));
}
console.log("Synced static assets into playground/public");