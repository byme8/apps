import babel from "@rolldown/plugin-babel";
import tailwindcss from "@tailwindcss/vite";
import react, { reactCompilerPreset } from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const NEVER_USED = [
  "@pierre/highlights",
  "@pierre/highlights/themes/loader",
  "@pierre/theming/themes",
  "shiki/engine/oniguruma",
  "shiki/wasm",
];

export default defineConfig({
  plugins: [react(), babel({ presets: [reactCompilerPreset()] }), tailwindcss()],
  resolve: {
    alias: [
      { find: "shiki/langs", replacement: "/src/code/languages.ts" },
      ...NEVER_USED.map((name) => ({
        find: new RegExp(`^${name}$`),
        replacement: "/src/code/leftOut.ts",
      })),
    ],
  },
  worker: { format: "es" },
  build: {
    target: "safari18",
    modulePreload: { polyfill: false },
    assetsInlineLimit: 0,
    chunkSizeWarningLimit: 2000,
    rolldownOptions: { input: ["index.html", "settings.html", "console.html"] },
  },
});
