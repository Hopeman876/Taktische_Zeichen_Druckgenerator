import { resolve } from "node:path";
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri erwartet einen festen Port und keine Bildschirm-Loeschung.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] }, fs: { allow: [".."] } },
  build: {
    target: "es2021",
    outDir: "dist",
    emptyOutDir: true,
    // Zwei Einstiege: Druckgenerator (Desktop-App und tz-web) und Spiele-Server (tz-spiele)
    rolldownOptions: {
      input: { index: resolve(import.meta.dirname, "index.html"), spiele: resolve(import.meta.dirname, "spiele.html") },
    },
  },
});
