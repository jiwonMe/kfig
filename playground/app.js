import init, { render } from "./wasm/kfig_wasm.js";

async function loadWasm() {
  const wasmCandidates = [
    new URL("./wasm/kfig_wasm_bg.wasm", import.meta.url),
    new URL("./pkg/kfig_wasm_bg.wasm", import.meta.url),
    new URL("../kfig-rs/kfig-wasm/pkg/kfig_wasm_bg.wasm", import.meta.url),
  ];
  let lastErr;
  for (const wasmUrl of wasmCandidates) {
    try {
      await init({ module_or_path: wasmUrl });
      return;
    } catch (e) {
      lastErr = e;
    }
  }
  throw lastErr ?? new Error("Could not load kfig-wasm (run tools/build-wasm.sh)");
}

async function loadManifest() {
  const res = await fetch("examples.json");
  return res.json();
}

async function loadExampleSource(path) {
  const bases = ["", "../"];
  for (const base of bases) {
    try {
      const res = await fetch(`${base}${path}`);
      if (res.ok) return await res.text();
    } catch {
      /* continue */
    }
  }
  throw new Error(`Could not load ${path}`);
}

function parseTranslate(transform) {
  if (!transform) return { x: 0, y: 0 };
  const m = transform.match(/translate\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)/);
  if (!m) return { x: 0, y: 0 };
  return { x: parseFloat(m[1]), y: parseFloat(m[2]) };
}

function renderKaTeX(root) {
  if (!window.katex) return;
  const svg = root.querySelector("svg");
  if (!svg) return;
  root.querySelectorAll("text[data-katex]").forEach((textEl) => {
    const tex = textEl.getAttribute("data-katex");
    if (!tex) return;
    const wrap = textEl.parentElement;
    if (!wrap || wrap.namespaceURI !== "http://www.w3.org/2000/svg") return;
    const fs = parseFloat(textEl.getAttribute("font-size") || "16");
    const { x, y } = parseTranslate(wrap.getAttribute("transform") || "");
    const fo = document.createElementNS("http://www.w3.org/2000/svg", "foreignObject");
    const w = Math.max(120, tex.length * fs * 0.55);
    const h = Math.max(28, fs * 1.6);
    fo.setAttribute("x", String(x - w / 2));
    fo.setAttribute("y", String(-y - h / 2));
    fo.setAttribute("width", String(w));
    fo.setAttribute("height", String(h));
    const div = document.createElement("div");
    div.setAttribute("xmlns", "http://www.w3.org/1999/xhtml");
    div.className = "kfig-katex";
    div.style.cssText = `width:100%;height:100%;display:flex;align-items:center;justify-content:center;font-size:${fs}px;color:#000`;
    try {
      window.katex.render(tex, div, { throwOnError: false, displayMode: false });
    } catch {
      div.textContent = tex;
    }
    fo.appendChild(div);
    wrap.replaceChild(fo, textEl);
  });
}

function setStatus(msg, isError = false) {
  const el = document.getElementById("status");
  el.textContent = msg;
  el.classList.toggle("error", isError);
}

let lastSvg = "";

function showSvg(svg) {
  const preview = document.getElementById("preview");
  preview.innerHTML = svg;
  renderKaTeX(preview);
  lastSvg = svg;
}

async function doRender() {
  const source = document.getElementById("source").value;
  setStatus("Rendering…");
  try {
    const raw = render(source);
    const out = JSON.parse(raw);
    if (out.ok) {
      showSvg(out.svg);
      setStatus("ok");
    } else {
      setStatus(out.error || "Render failed", true);
    }
  } catch (e) {
    setStatus(String(e), true);
  }
}

function downloadBlob(blob, filename) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

function downloadSvg() {
  if (!lastSvg) return;
  downloadBlob(new Blob([lastSvg], { type: "image/svg+xml" }), "figure.svg");
}

function downloadPng() {
  if (!lastSvg) return;
  const svg = lastSvg;
  const img = new Image();
  const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  img.onload = () => {
    const canvas = document.createElement("canvas");
    canvas.width = img.naturalWidth || 800;
    canvas.height = img.naturalHeight || 600;
    const ctx = canvas.getContext("2d");
    ctx.fillStyle = "#ffffff";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(img, 0, 0);
    canvas.toBlob((blob) => {
      if (blob) downloadBlob(blob, "figure.png");
      URL.revokeObjectURL(url);
    });
  };
  img.onerror = () => URL.revokeObjectURL(url);
  img.src = url;
}

function buildExampleList(examples) {
  const list = document.getElementById("example-list");
  const filter = document.getElementById("example-filter");
  let current = null;

  const draw = (query = "") => {
    list.innerHTML = "";
    const q = query.toLowerCase();
    for (const ex of examples) {
      if (q && !ex.title.toLowerCase().includes(q)) continue;
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.setAttribute("aria-current", current === ex.id ? "true" : "false");

      if (ex.thumbnail) {
        const img = document.createElement("img");
        const thumb = ex.thumbnail;
        img.src = thumb.startsWith("..") ? thumb : `../${thumb}`;
        img.alt = "";
        img.loading = "lazy";
        img.addEventListener("error", () => {
          if (!img.dataset.fallback) {
            img.dataset.fallback = "1";
            img.src = thumb;
          }
        });
        btn.appendChild(img);
      } else {
        const span = document.createElement("span");
        span.className = "thumb-fallback";
        btn.appendChild(span);
      }

      const title = document.createElement("span");
      title.className = "example-title";
      title.textContent = ex.title;
      btn.appendChild(title);

      btn.addEventListener("click", async () => {
        current = ex.id;
        draw(filter.value);
        try {
          const text = await loadExampleSource(ex.path);
          document.getElementById("source").value = text;
          await doRender();
        } catch (e) {
          setStatus(String(e), true);
        }
      });
      li.appendChild(btn);
      list.appendChild(li);
    }
  };

  filter.addEventListener("input", () => draw(filter.value));
  draw();
}

async function main() {
  await loadWasm();
  const manifest = await loadManifest();
  buildExampleList(manifest.examples);

  document.getElementById("render-btn").addEventListener("click", doRender);
  document.getElementById("download-svg").addEventListener("click", downloadSvg);
  document.getElementById("download-png").addEventListener("click", downloadPng);

  let debounce;
  document.getElementById("source").addEventListener("input", () => {
    clearTimeout(debounce);
    debounce = setTimeout(doRender, 400);
  });

  const first = manifest.examples[0];
  if (first) {
    try {
      document.getElementById("source").value = await loadExampleSource(first.path);
      await doRender();
    } catch (e) {
      setStatus(String(e), true);
    }
  }
}

main().catch((e) => setStatus(String(e), true));