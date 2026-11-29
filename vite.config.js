import { defineConfig } from "vite";

// Tauri expects a fixed port. In a plain browser, /api goes to the dev bridge (npm run bridge).
export default defineConfig({
  clearScreen: false,
  server: { port: 5173, strictPort: true, proxy: { "/api": "http://127.0.0.1:8787" } },
  build: { target: "es2021", outDir: "dist", assetsInlineLimit: 0 },
});
