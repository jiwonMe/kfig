import type { ExamplesManifest } from "../types";

const BASE = import.meta.env.BASE_URL;

export async function fetchManifest(): Promise<ExamplesManifest> {
  const res = await fetch(`${BASE}examples.json`);
  if (!res.ok) throw new Error("examples.json을 불러올 수 없습니다");
  return res.json() as Promise<ExamplesManifest>;
}

export async function loadExampleSource(path: string): Promise<string> {
  const res = await fetch(`${BASE}${path}`);
  if (!res.ok) throw new Error(`예제를 불러올 수 없습니다: ${path}`);
  return res.text();
}

export function thumbUrl(thumbnail: string | null): string | null {
  if (!thumbnail) return null;
  return `${BASE}${thumbnail}`;
}