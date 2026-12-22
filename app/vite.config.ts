import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

// The mock-up is one self-contained page, so that it can be opened anywhere.
export default defineConfig(({ mode }) =>
  mode === 'mockup'
    ? {
        plugins: [svelte(), viteSingleFile()],
        build: { outDir: 'dist-mockup', rolldownOptions: { input: 'mockup.html' } },
      }
    : { plugins: [svelte()] },
);
