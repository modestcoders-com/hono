const WebTorrent = require('webtorrent')
const client = new WebTorrent
const path = require('path')
const fs = require('fs')

class webtorrent {
    constructor(){
        this.client = new WebTorrent
        this.pages = ''
        this.public = ''
        this.hono = ''
        this.init()
    }

    async init(){
        if(fs.existsSync(path.join(process.cwd(), '/database/pages.db'))){ this.pages = await path.join(process.cwd(), '/database/pages.db') }
        if(fs.existsSync(path.join(process.cwd(), '/database/public.db'))){ this.public = await path.join(process.cwd(), '/database/public.db') }
        if(fs.existsSync(path.join(process.cwd(), '/database/channels/hono official.db'))){ this.hono = await path.join(process.cwd(), '/database/channels/hono official.db') }
        
        this.client.seed(this.hono, async (torrent) => { console.log( 'hono => ' + await torrent.magnetURI )} )
        this.client.seed(this.pages, async (torrent) => { console.log( 'pages => ' + await torrent.magnetURI )} )
        this.client.seed(this.public, async (torrent) => { console.log( 'public => ' + await torrent.magnetURI )} )

    }

    addNewTorrent(magnetURI){
        client.add( magnetURI, { path: '/database/channels' }, () => { 
                this.file = WebTorrent.files.find( (file) => { return file.name.endsWith('.db')  } )   } )
    }

    seedTorrent(channel){
        client.seed(channel, function (torrent) { 
            console.log('Client is seeding ' + torrent.magnetURI)  
            // localStorage.setItem(`${channel}+_magnet`, torrent.magnetURI)
        })
    }

    removeTorrent(){
        // pass
    }
}

export default webtorrent