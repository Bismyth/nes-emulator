import { defineConfig } from "vite";
import { fileURLToPath } from "node:url";
import wasm from "vite-plugin-wasm";

// const themeCss = Object.entries(themes).map(([name, colors]) => {
//   const selector = name === "classic" ? ":root" : `:root[data-theme=${JSON.stringify(name)}]`;
//   const declarations = Object.entries(colors)
//     .map(([property, value]) => `  ${property}: ${value};`)
//     .join("\n");
//   return `${selector} {\n${declarations}\n}`;
// }).join("\n");

// https://vite.dev/config/
export default defineConfig({
  base: "./",
  devtools: {
    // Remove this `apply` property to enable devtools for build as well
    apply: "serve",
  },
  build: {
    rollupOptions: {
      input: [
        fileURLToPath(new URL("./index.html", import.meta.url)),
        // fileURLToPath(new URL("./rom-attribution.html", import.meta.url)),
      ],
    },
  },
  plugins: [
    wasm(),
    // {
    //   name: "theme-css",
    //   transformIndexHtml() {
    //     return [{ tag: "style", children: themeCss, injectTo: "head-prepend" }];
    //   },
    // },
  ],
});
