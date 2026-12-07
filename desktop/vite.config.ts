import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const dirActual = path.dirname(fileURLToPath(import.meta.url));
const dirGenerated = path.resolve(dirActual, '../generated/desktop');

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  resolve: {
    alias: {
      '@generated': dirGenerated,
      '@': path.resolve(dirActual, 'src'),
    },
  },
  server: {
    host: '0.0.0.0',
    port: 1420,
    strictPort: true,
    allowedHosts: true,
    fs: {
      allow: [path.resolve(dirActual, '..')],
    },
  },
  preview: {
    host: '0.0.0.0',
    port: 4173,
    allowedHosts: true,
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: ['es2022', 'chrome105', 'safari15'],
    sourcemap: false,
  },
});
