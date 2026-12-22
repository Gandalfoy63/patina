import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// Must match build.devUrl in crates/mobile/tauri.conf.json.
const TAURI_DEV_PORT = 1421;
// Vite runs this file in Node; only its environment is read here.
declare const process: { env: Record<string, string | undefined> };

// The Tauri CLI sets this for a phone on the network during `tauri android dev`.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: TAURI_DEV_PORT,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: TAURI_DEV_PORT + 1 } : undefined,
  },
});
