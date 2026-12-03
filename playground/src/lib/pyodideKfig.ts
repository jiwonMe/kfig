const PYODIDE_INDEX = "https://cdn.jsdelivr.net/pyodide/v0.27.7/full/";

const PY_MODULES = [
  "__init__.py",
  "__main__.py",
  "assets.py",
  "browser.py",
  "cli.py",
  "errors.py",
  "geom.py",
  "lang.py",
  "model.py",
  "render.py",
  "scene.py",
  "shapely_robust.py",
  "runtime.py",
];

type PyodideInterface = {
  FS: {
    mkdirTree: (p: string) => void;
    writeFile: (p: string, data: string) => void;
  };
  loadPackage: (names: string[]) => Promise<void>;
  runPythonAsync: (code: string) => Promise<unknown>;
  globals: { get: (name: string) => (t: string, s: number) => string };
};

let pyodideReady: Promise<PyodideInterface> | null = null;

async function loadPyodideFromCdn(): Promise<PyodideInterface> {
  const mod = await import(/* @vite-ignore */ `${PYODIDE_INDEX}pyodide.mjs`);
  const loadPyodide = mod.loadPyodide as (opts: { indexURL: string }) => Promise<PyodideInterface>;
  return loadPyodide({ indexURL: PYODIDE_INDEX });
}

async function fetchText(url: string): Promise<string> {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`fetch ${url}: ${r.status}`);
  return r.text();
}

async function mountKfig(pyodide: PyodideInterface, baseUrl: string) {
  pyodide.FS.mkdirTree("/kfig");
  await Promise.all(
    PY_MODULES.map(async (name) => {
      const text = await fetchText(`${baseUrl}/kfig/${name}`);
      pyodide.FS.writeFile(`/kfig/${name}`, text);
    }),
  );
  await pyodide.runPythonAsync("import sys\nsys.path.insert(0, '/')\n");
}

export type PyLoadProgress = (message: string) => void;

export async function ensurePyodideKfig(onProgress?: PyLoadProgress): Promise<PyodideInterface> {
  if (!pyodideReady) {
    pyodideReady = (async () => {
      onProgress?.("Pyodide 로딩 중…");
      const pyodide = await loadPyodideFromCdn();
      onProgress?.("numpy · scipy 로딩 중…");
      await pyodide.loadPackage(["numpy", "scipy", "micropip"]);
      onProgress?.("matplotlib · contourpy · shapely…");
      await pyodide.runPythonAsync(`
import micropip
await micropip.install("shapely==2.0.6")
for _pkg in ("matplotlib", "contourpy"):
    await micropip.install(_pkg)
`);
      const base = `${self.location.origin}${import.meta.env.BASE_URL}`.replace(/\/$/, "");
      onProgress?.("kfig Python 소스 마운트…");
      await mountKfig(pyodide, base);
      await pyodide.runPythonAsync("from kfig.browser import compile_and_solve_json\n");
      onProgress?.("Python 컴파일러 준비됨");
      return pyodide;
    })();
  }
  return pyodideReady;
}

export async function compileKfigInPyodide(
  pyodide: PyodideInterface,
  source: string,
  seed = 0,
): Promise<unknown> {
  const fn = pyodide.globals.get("compile_and_solve_json");
  const json = fn(source, seed);
  return JSON.parse(json) as unknown;
}