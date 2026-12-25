import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Aucune ressource externe : l'application fonctionne entièrement hors ligne (§4).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2021", outDir: "dist", emptyOutDir: true },
});
