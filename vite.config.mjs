import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { resolve } from 'path'

export default defineConfig({
  root: 'src/renderer',
  plugins: [vue()],
  resolve: {
    alias: {
      '@renderer': resolve(__dirname, 'src/renderer/src')
    }
  },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: true
  },
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    outDir: '../../dist',
    emptyOutDir: true,
    target: process.env.TAURI_PLATFORM === 'windows' ? 'chrome105' : 'safari13',
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_DEBUG,
    rollupOptions: {
      // Node-native Module – werden nur im Tauri-Kontext dynamisch geladen
      external: [
        'webtorrent',
        'webtorrent-hybrid',
        'bittorrent-dht',
        'sqlite',
        'sqlite3',
        'bittorrent-protocol',
        'bittorrent-tracker',
        'torrent-discovery',
        'create-torrent',
        'parse-torrent',
        'ut_metadata',
        'ut_pex',
        'simple-peer',
        'speed-limiter',
        'net',
        'dns',
        'tls',
        '@tauri-apps/plugin-fs'
      ]
    }
  }
})
