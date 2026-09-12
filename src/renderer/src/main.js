// Mock global Node/Electron APIs for a smooth transition to Tauri
window.fs = window.fs || {
  existsSync: () => false,
  createWriteStream: () => ({ write: () => {}, end: () => {} })
};
window.path = window.path || {
  join: (...args) => args.join('/')
};
window.process = window.process || {
  cwd: () => '/'
};

import 'bootstrap/dist/css/bootstrap.min.css'
import 'bootstrap/dist/js/bootstrap.min.js'
import './style/css/photon.css'
import './style/css/styles.css'


import './scripts/indexedDB/index';
import './scripts/indexedDB/userdata';
import './scripts/indexedDB/channeldata';

import './scripts/encryption/index';

// WebTorrent wird nur im Tauri-Kontext geladen (Node-APIs benötigt)
// Für den Browser-Dev-Modus: simulierte Version
if (window.__TAURI__) {
  import('./scripts/torrent/webtorrent');
  import('./scripts/torrent/seeder');
} else {
  console.log('🔧 Dev-Modus: WebTorrent deaktiviert (nur im Tauri-Build aktiv)');
}

import { createApp } from 'vue'
import App from './App.vue'

// DB initialisieren (Tauri → SQLite, Browser → IndexedDB)
import { getDB } from './db/provider.js'
getDB().then(db => {
  console.log('📀 DB bereit:', db.constructor.name)
  createApp(App).mount('#app')
}).catch(err => {
  console.error('❌ DB-Fehler:', err)
  createApp(App).mount('#app')
})

