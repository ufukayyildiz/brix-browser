import { defineConfig } from 'vite';

export default defineConfig({
  build: {
    // Preserve the Vite 6 browser floor. Vite 8 otherwise defaults to Safari
    // 16.4, which is newer than the WebKit shipped with supported macOS 12.
    target: ['chrome87', 'edge88', 'firefox78', 'safari14'],
  },
});
