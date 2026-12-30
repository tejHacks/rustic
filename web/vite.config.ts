import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [react()],
  build: { chunkSizeWarningLimit: 1000 }, // served from this computer, so size barely matters
  server: { proxy: { '/api': 'http://127.0.0.1:4500' } },
})
