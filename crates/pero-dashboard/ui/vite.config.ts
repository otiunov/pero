import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  // Relative addresses: the pages are served below a path that starts with a key.
  base: "./",
  build: {
    // Outside the project: the Rust build reads the pages there.
    outDir: "../pages/dist",
    emptyOutDir: true,
  },
  plugins: [react()],
});
