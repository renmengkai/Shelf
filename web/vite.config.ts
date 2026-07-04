/// <reference types="vitest" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Shelf SPA。base 相对路径,便于后续由 Rust app_server 直接托管静态产物。
export default defineConfig({
  plugins: [react()],
  base: "./",
  server: { port: 5173 },
  test: {
    globals: true,
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
    css: false,
  },
});
