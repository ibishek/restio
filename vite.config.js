import { buildSync } from "esbuild";
import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import adapter from "@sveltejs/adapter-static";

const appVersion = readFileSync(".version", "utf8").trim();

const host = process.env.TAURI_DEV_HOST;

// In development the page comes from Vite, outside Tauri's asset protocol.
// Let SvelteKit nonce its own bootstrap and enable only the Vite HMR socket.
const { app } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const devDirectives = Object.fromEntries(
  Object.entries(app.security.csp).map(([key, sources]) => [
    key,
    String(sources).replaceAll("'", "").split(" "),
  ]),
);
devDirectives["connect-src"].push(host ? `ws://${host}:1421` : "ws://localhost:1420");

export default defineConfig(async ({ command }) => ({
  define: {
    // The API and Faker run entirely inside QuickJS. Only source text enters the worker.
    __SCRIPT_API__: JSON.stringify(
      buildSync({
        entryPoints: ["src/lib/utils/scriptGuest.ts"],
        tsconfigRaw: {},
        bundle: true,
        write: false,
        format: "iife",
        globalName: "RestioGuest",
        target: "es2022",
        minify: true,
        charset: "utf8",
      }).outputFiles[0].text,
    ),
    __APP_VERSION__: JSON.stringify(appVersion),
  },
  plugins: [
    {
      name: "restio-worker-csp",
      /** @param {import("vite").ViteDevServer} server */
      configureServer(server) {
        server.middlewares.use((req, res, next) => {
          // Development workers import their dependencies from the Vite server.
          if (req.url?.split("?")[0] === "/src/lib/utils/script.worker.ts") {
            res.setHeader(
              "Content-Security-Policy",
              "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'none'; worker-src 'none'",
            );
          }
          next();
        });
      },
    },
    tailwindcss(),
    sveltekit({
      ...(command === "serve" ? { csp: { directives: devDirectives } } : {}),
      preprocess: vitePreprocess(),
      adapter: adapter({
        fallback: "index.html",
      }),
    }),
  ],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  build: {
    chunkSizeWarningLimit: 1000,
  },
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
