// Seeder – lädt WebTorrent dynamisch
let WebTorrent;

async function getWebTorrent() {
  if (!WebTorrent) {
    try {
      const mod = await import('webtorrent-hybrid');
      WebTorrent = mod.default || mod;
    } catch (e) {
      try {
        const mod = await import('webtorrent');
        WebTorrent = mod.default || mod;
      } catch (e2) {
        console.warn('WebTorrent nicht verfügbar – Seeder deaktiviert');
        return null;
      }
    }
  }
  return WebTorrent;
}

export async function seedFile(file) {
  const WT = await getWebTorrent();
  if (!WT) return;
  
  const client = new WT();
  client.seed(file, torrent => {
    console.log('Magnet URI:', torrent.magnetURI);
  });
  return client;
}

// File-Input-Listener (optional, für Browser-Umgebungen)
document.addEventListener('DOMContentLoaded', () => {
  const input = document.querySelector('input[type=file]');
  if (input) {
    input.addEventListener('change', () => {
      if (input.files.length > 0) {
        seedFile(input.files[0]);
      }
    });
  }
});
