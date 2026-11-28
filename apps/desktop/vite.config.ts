import { fileURLToPath } from 'node:url';

import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

/** The port `tauri.conf.json` expects the dev server on. */
const DEV_SERVER_PORT = 5173;
/** Oldest WebView the app runs in: WebView2 on Windows, WebKit elsewhere. */
const BUILD_TARGETS = { windows: 'chrome105', other: 'safari14' };

const host = process.env.TAURI_DEV_HOST;
const debug = Boolean(process.env.TAURI_ENV_DEBUG);
const targetsWindows = process.env.TAURI_ENV_PLATFORM === 'windows';

function fromRoot(path: string): string {
  return fileURLToPath(new URL(path, import.meta.url));
}

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  resolve: {
    alias: {
      $lib: fromRoot('./src/lib'),
      $features: fromRoot('./src/features'),
      $brand: fromRoot('../../brand'),
    },
  },
  // Keep Rust compiler errors visible in the terminal.
  clearScreen: false,
  server: {
    port: DEV_SERVER_PORT,
    strictPort: true,
    host: host ?? false,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  build: {
    target: targetsWindows ? BUILD_TARGETS.windows : BUILD_TARGETS.other,
    minify: !debug,
    sourcemap: debug,
    rolldownOptions: {
      input: {
        popup: fromRoot('./popup.html'),
        settings: fromRoot('./settings.html'),
        widget: fromRoot('./widget.html'),
      },
    },
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.test.ts'],
  },
});
