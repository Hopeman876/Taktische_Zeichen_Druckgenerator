import { resolve } from "node:path";
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri erwartet einen festen Port und keine Bildschirm-Loeschung.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  build: {
    target: "es2021",
    outDir: "dist",
    emptyOutDir: true,
    // Zwei Einstiege: Druckgenerator (Desktop-App und tz-web) und Spiele-Server (tz-spiele)
    rollupOptions: {
      input: { index: resolve(__dirname, "index.html"), spiele: resolve(__dirname, "spiele.html") },
    },
  },
});
