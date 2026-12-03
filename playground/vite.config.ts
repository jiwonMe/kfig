import path from "path";
import { fileURLToPath } from "url";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const playgroundDir = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  base: "/kfig/",
  build: {
    target: "es2022",
  },
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@wasm": path.resolve(playgroundDir, "wasm"),
    },
  },
  worker: {
    format: "es",
  },
  server: {
    port: 5173,
    strictPort: true,
  },
  preview: {
    port: 4173,
    strictPort: true,
  },
});