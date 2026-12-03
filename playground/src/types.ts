export type RenderEngine = "python" | "rust";

export type ExampleEntry = {
  id: string;
  title: string;
  path: string;
  thumbnail: string | null;
};

export type ExamplesManifest = {
  examples: ExampleEntry[];
};

export type RenderResult =
  | { ok: true; svg: string }
  | { ok: false; error: string };

export type WorkerOut =
  | { type: "ready" }
  | { type: "status"; message: string }
  | { type: "result"; data: RenderResult; requestId: number }
  | { type: "error"; error: string; requestId: number };

export type WorkerIn =
  | { type: "render"; source: string; requestId: number; seed?: number }
  | { type: "cancel"; requestId: number };

export type PreviewState =
  | { kind: "idle" }
  | { kind: "loading"; message: string }
  | { kind: "ok"; svg: string }
  | { kind: "error"; message: string };