import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { readFileSync } from "node:fs";

// The one place the version lives: [workspace.package] in the root Cargo.toml.
const version = /\[workspace\.package\][^[]*?version\s*=\s*"([^"]+)"/.exec(readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8"))![1];

export default defineConfig({
  base: "./",
  plugins: [svelte()],
  define: { __APP_VERSION__: JSON.stringify(version) },
  clearScreen: false,
  // Without the app around it, `pnpm dev` talks to `cargo run -p fluidmileage-devserver`.
  server: { port: 5173, strictPort: true, proxy: { "/call": "http://127.0.0.1:5174" } },
  build: { target: "es2022", sourcemap: false, chunkSizeWarningLimit: 900 },
  test: { environment: "node" },
} as never);
