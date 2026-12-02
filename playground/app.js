import { createKfigEditor, setEditorDoc, getEditorText } from "./editor.js";

const WASM_URLS = [
  new URL("./wasm/kfig_wasm_bg.wasm", import.meta.url),
  new URL("./pkg/kfig_wasm_bg.wasm", import.meta.url),
  new URL("../kfig-rs/kfig-wasm/pkg/kfig_wasm_bg.wasm", import.meta.url),
];

let editorView = null;
let lastSvg = "";
let renderSeq = 0;
let activeRenderId = 0;
let worker = null;
let workerReady = false;
let wasmLoading = true;
let renderInFlight = false;
let pendingRender = null;
let debounceTimer;

function setPreviewStatus(msg, isError = false) {
  const el = document.getElementById("preview-status");
  el.textContent = msg;
  el.classList.toggle("error", isError);
  el.hidden = !msg;
}

function refreshStatusLine() {
  if (wasmLoading) {
    setPreviewStatus("WASM 로딩 중…");
    return;
  }
  if (renderInFlight) {
    setPreviewStatus("렌더링 중…");
    return;
  }
  const err = document.getElementById("preview-status").classList.contains("error");
  if (!err) setPreviewStatus("");
}

function renderKaTeX(root) {
  if (!window.katex) return;
  root.querySelectorAll(".kfig-katex[data-katex], [data-katex].kfig-katex").forEach((el) => {
    const tex = el.getAttribute("data-katex");
    if (!tex || el.dataset.katexDone) return;
    try {
      window.katex.render(tex, el, { throwOnError: false, displayMode: false });
      el.dataset.katexDone = "1";
    } catch {
      el.textContent = tex;
    }
  });
}

function showSvg(svg) {
  const pane = document.getElementById("preview");
  pane.innerHTML = svg;
  renderKaTeX(pane);
  lastSvg = svg;
  document.getElementById("preview-status").classList.remove("error");
}

function terminateWorker() {
  if (worker) {
    worker.terminate();
    worker = null;
  }
  workerReady = false;
  renderInFlight = false;
}

function onWorkerMessage(ev) {
  const msg = ev.data;
  if (msg.type === "ready") {
    wasmLoading = false;
    workerReady = true;
    if (pendingRender && pendingRender.id === activeRenderId) {
      const { id, source } = pendingRender;
      pendingRender = null;
      renderInFlight = true;
      worker.postMessage({
        type: "render",
        id,
        source,
        wasmUrl: WASM_URLS[0].href,
      });
    }
    refreshStatusLine();
    return;
  }
  if (msg.type === "result" || msg.type === "error") {
    renderInFlight = false;
    if (msg.id !== activeRenderId) {
      refreshStatusLine();
      return;
    }
    pendingRender = null;
    if (msg.type === "error") {
      setPreviewStatus(msg.error || "Render failed", true);
      return;
    }
    try {
      const out = JSON.parse(msg.raw);
      if (out.ok) {
        showSvg(out.svg);
        setPreviewStatus("");
      } else {
        setPreviewStatus(out.error || "Render failed", true);
      }
    } catch (e) {
      setPreviewStatus(String(e), true);
    }
    refreshStatusLine();
  }
}

function spawnWorker() {
  terminateWorker();
  wasmLoading = true;
  worker = new Worker(new URL("./render-worker.js", import.meta.url), { type: "module" });
  worker.addEventListener("message", onWorkerMessage);
  worker.addEventListener("error", (e) => {
    renderInFlight = false;
    wasmLoading = false;
    setPreviewStatus(String(e.message || e), true);
  });
  refreshStatusLine();
  worker.postMessage({ type: "init", wasmUrl: WASM_URLS[0].href });
}

function queueRender(source) {
  const id = ++renderSeq;
  activeRenderId = id;
  pendingRender = { id, source };

  if (renderInFlight && worker) {
    spawnWorker();
    refreshStatusLine();
    return;
  }
  if (!worker) {
    spawnWorker();
    return;
  }
  if (!workerReady) {
    refreshStatusLine();
    return;
  }
  renderInFlight = true;
  worker.postMessage({
    type: "render",
    id,
    source,
    wasmUrl: WASM_URLS[0].href,
  });
  refreshStatusLine();
}

function scheduleRender() {
  clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => {
    if (!editorView) return;
    queueRender(getEditorText(editorView));
  }, 400);
}

function renderNow() {
  clearTimeout(debounceTimer);
  if (!editorView) return;
  queueRender(getEditorText(editorView));
}

async function loadManifest() {
  const res = await fetch("examples.json");
  return res.json();
}

async function loadExampleSource(path) {
  const bases = ["", "../", "../../"];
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
          setEditorDoc(editorView, text);
          renderNow();
        } catch (e) {
          setPreviewStatus(String(e), true);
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
  spawnWorker();
  const mount = document.getElementById("editor-mount");
  editorView = createKfigEditor(mount, "", scheduleRender);

  document.getElementById("render-btn").addEventListener("click", renderNow);
  document.getElementById("download-svg").addEventListener("click", downloadSvg);
  document.getElementById("download-png").addEventListener("click", downloadPng);

  const manifest = await loadManifest();
  buildExampleList(manifest.examples);

  const first = manifest.examples[0];
  if (first) {
    loadExampleSource(first.path)
      .then((text) => {
        setEditorDoc(editorView, text);
        renderNow();
      })
      .catch((e) => setPreviewStatus(String(e), true));
  }
}

main().catch((e) => setPreviewStatus(String(e), true));