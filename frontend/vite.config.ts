import {defineConfig} from "vite";
import {svelte} from "@sveltejs/vite-plugin-svelte";
import path from "node:path";

const host: string | undefined = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
// 导出对象而非 async 工厂，`vitest.config.ts` 需要复用此对象
export default defineConfig({
  plugins: [svelte()],
  build: {
    // 显式钉住下限，不跟 Vite 每个大版本的 baseline 漂移。
    // 真正的门槛是 color-mix()（全仓 44 处，需 Chromium 111+），target 管不到 CSS 特性，
    // 调到 87/105 只会让 JS 多转译、体积变大，换不来任何兼容性。
    target: "chrome111",
    rolldownOptions: {
      input: {
        app: "app.html",
        help: "help.html",
      },
    },
  },
  resolve: {
    alias: {
      $actions: path.resolve(import.meta.dirname, "./src/lib/actions"),
      $assets: path.resolve(import.meta.dirname, "./src/assets"),
      $commands: path.resolve(import.meta.dirname, "./src/lib/commands"),
      $components: path.resolve(import.meta.dirname, "./src/components"),
      $constants: path.resolve(import.meta.dirname, "./src/lib/constants"),
      $controllers: path.resolve(import.meta.dirname, "./src/lib/controllers"),
      $pages: path.resolve(import.meta.dirname, "./src/pages"),
      $resources: path.resolve(import.meta.dirname, "./src/lib/resources"),
      $routing: path.resolve(import.meta.dirname, "./src/lib/routing"),
      $services: path.resolve(import.meta.dirname, "./src/lib/services"),
      $static: path.resolve(import.meta.dirname, "./src/static"),
      $stores: path.resolve(import.meta.dirname, "./src/lib/stores"),
      $styles: path.resolve(import.meta.dirname, "./src/styles"),
      $types: path.resolve(import.meta.dirname, "./src/lib/types"),
      $utils: path.resolve(import.meta.dirname, "./src/lib/utils"),
    },
  },
  optimizeDeps: {
    include: ["phosphor-svelte"],
    exclude: ["open-props"],
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 14650,
    strictPort: true,
    host: host || false,
    ws: host
      ? {
          protocol: "ws",
          host,
          port: 14651,
        }
      : undefined,
    watch: {
      ignored: ["**/backend/**"],
    },
    fs: {
      strict: true,
    },
  },
});
