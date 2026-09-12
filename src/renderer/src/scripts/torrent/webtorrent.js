// WebTorrent wird dynamisch geladen – im Tauri-Kontext (Node) oder Browser
let WebTorrent;

async function getWebTorrent() {
  if (!WebTorrent) {
    try {
      // Versuche zuerst webtorrent-hybrid (Browser-kompatibel)
      const mod = await import('webtorrent-hybrid');
      WebTorrent = mod.default || mod;
    } catch (e) {
      try {
        // Fallback: normaler webtorrent
        const mod = await import('webtorrent');
        WebTorrent = mod.default || mod;
      } catch (e2) {
        console.warn('WebTorrent nicht verfügbar – dezentrale Features deaktiviert');
        return null;
      }
    }
  }
  return WebTorrent;
}

// Beispiel: Magnet-Link hinzufügen
export async function addMagnet(magnetURI) {
  const WT = await getWebTorrent();
  if (!WT) return;
  
  const client = new WT();
  client.add(magnetURI, torrent => {
    console.log('Torrent info hash:', torrent.infoHash);
    torrent.files.forEach(file => {
      file.getBuffer((err, buffer) => {
        if (err) throw err;
        // Buffer verarbeiten
      });
    });
  });
  return client;
}

// Test-Aufruf (optional)
// addMagnet('magnet:?xt=urn:btih:...');
