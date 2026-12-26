import { defineConfig } from "vite";

// Configuración mínima de Vite para consumir el módulo generado por wasm-pack en src/pkg.
export default defineConfig({
  resolve: {
    alias: {
      "@": "/src",
      "@pkg": "/src/pkg",
    },
  },
  server: {
    fs: {
      allow: [".."],
    },
  },
  build: {
    target: "es2022",
  },
});
