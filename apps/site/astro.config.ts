import { fileURLToPath } from 'node:url';

import { defineConfig } from 'astro/config';

function fromRoot(path: string): string {
  return fileURLToPath(new URL(path, import.meta.url));
}

export default defineConfig({
  // Keeps HTML's rule that a line break is a space, so words and keys stay apart.
  compressHTML: true,
  vite: {
    resolve: {
      alias: {
        // The artwork and screenshots the app and the README use too.
        $brand: fromRoot('../../brand'),
        $media: fromRoot('../../docs/media'),
      },
    },
  },
});
