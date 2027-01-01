import { defineConfig } from "vite";
import { fileURLToPath, URL } from "node:url";

const page = (name: string) => fileURLToPath(new URL(name, import.meta.url));

export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "0.0.0.0",
  },
  build: {
    target: "es2021",
    minify: "esbuild",
    sourcemap: false,
    rollupOptions: {
      input: {
        main: page("index.html"),
        notch: page("notch.html"),
        pad: page("pad.html"),
      },
    },
  },
});
