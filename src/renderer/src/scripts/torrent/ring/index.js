// Ring – WebTorrent-Engine für dezentrale Datenbank-Synchronisation
// Lädt WebTorrent dynamisch für Browser- und Tauri-Kompatibilität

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
        console.warn('WebTorrent nicht verfügbar – Ring deaktiviert');
        return null;
      }
    }
  }
  return WebTorrent;
}

class Ring {
    constructor(){
        this.client = null;
        this.pages = '';
        this.public = '';
        this.hono = '';
        this.ready = false;
    }

    async init(){
        const WT = await getWebTorrent();
        if (!WT) return;
        
        this.client = new WT();
        
        // Mock für Browser-Umgebung (fs, path, process sind ggf. nicht verfügbar)
        const fs = window.fs || { existsSync: () => false };
        const path = window.path || { join: (...args) => args.join('/') };
        const cwd = (window.process && window.process.cwd) ? window.process.cwd() : '/';
        
        if (fs.existsSync(path.join(cwd, '/database/pages.db'))) {
            this.pages = path.join(cwd, '/database/pages.db');
        }
        if (fs.existsSync(path.join(cwd, '/database/public.db'))) {
            this.public = path.join(cwd, '/database/public.db');
        }
        if (fs.existsSync(path.join(cwd, '/database/channels/hono official.db'))) {
            this.hono = path.join(cwd, '/database/channels/hono official.db');
        }
        
        if (this.hono) {
            this.client.seed(this.hono, (torrent) => { console.log('hono => ' + torrent.magnetURI); });
        }
        if (this.pages) {
            this.client.seed(this.pages, (torrent) => { console.log('pages => ' + torrent.magnetURI); });
        }
        if (this.public) {
            this.client.seed(this.public, (torrent) => { console.log('public => ' + torrent.magnetURI); });
        }
        
        this.ready = true;
        console.log('Ring initialisiert – bereit für dezentrale Kommunikation');
    }

    addNewTorrent(magnetURI){
        if (!this.client) return;
        this.client.add(magnetURI, { path: '/database/channels' }, () => { 
            console.log('Neuer Torrent hinzugefügt:', magnetURI);
        });
    }

    seedTorrent(channel){
        if (!this.client) return;
        this.client.seed(channel, (torrent) => { 
            console.log('Seeding:', torrent.magnetURI);  
        });
    }

    removeTorrent(){
        // pass
    }
}

const ring = new Ring();
export default ring;
export { Ring };
