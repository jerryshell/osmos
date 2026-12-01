import { defineConfig } from "vite";
import solidPlugin from "@solidjs/vite-plugin";

export default defineConfig({
  plugins: [solidPlugin()],
  server: {
    port: 8000,
    warmup: { clientFiles: ["./src/index.tsx"] },
  },
  optimizeDeps: {
    include: ["pixi.js", "solid-js", "@solidjs/web"],
    exclude: ["@ui-sdk/core"],
  },
  build: {
    target: "esnext",
  },
});
