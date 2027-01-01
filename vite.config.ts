import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

const dir = (p: string) => fileURLToPath(new URL(p, import.meta.url));

export default defineConfig({
  root: dir('./ui'),
  plugins: [svelte({ configFile: dir('./svelte.config.js') })],
  resolve: {
    alias: { $lib: dir('./ui/src/lib'), $looks: dir('./looks') },
    // Vitest needs the browser build of Svelte to mount components.
    conditions: process.env.VITEST ? ['browser'] : undefined,
  },
  clearScreen: false,
  server: { port: 1420, strictPort: true, fs: { allow: [dir('.')] } },
  // Below 123 `light-dark()` is rewritten into something that only works with a `color-scheme` in the style sheet.
  build: { target: 'chrome123', outDir: dir('./dist'), emptyOutDir: true, chunkSizeWarningLimit: 900 },
  test: { environment: 'jsdom', include: ['src/**/*.test.ts', 'tests/**/*.test.ts'] },
});
