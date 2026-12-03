import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource/geist-sans/400.css";
import "@fontsource/geist-sans/500.css";
import "@fontsource/geist-sans/600.css";
import "@fontsource/geist-mono/400.css";
import "@fontsource/geist-mono/500.css";
import "./index.css";
import App from "./App";
import { ThemeProvider } from "./lib/theme";

if (typeof window !== "undefined" && new URLSearchParams(window.location.search).get("harness") === "1") {
  window.__KFIG_BOOT = import("./lib/harnessApi").then((m) => {
    m.installHarnessApi();
  });
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ThemeProvider>
      <App />
    </ThemeProvider>
  </StrictMode>,
);