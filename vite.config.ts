import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

/** The port that `devUrl` in tauri.conf.json names. */
const DEV_PORT = 1420;

export default defineConfig({
  plugins: [svelte()],
  // The errors of the Rust build stay visible in the same terminal
  clearScreen: false,
  server: { port: DEV_PORT, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/target/**"] } },
  // The window is always the WebView2 of an up-to-date Windows 11
  build: { target: "chrome140" },
});
