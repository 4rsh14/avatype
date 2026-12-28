import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    target: "es2021",
    minify: "oxc",
    sourcemap: false,
    rollupOptions: {
      // Two windows, two entries: main app + recording overlay pill.
      input: {
        main: "index.html",
        overlay: "overlay.html",
      },
    },
  },
});
