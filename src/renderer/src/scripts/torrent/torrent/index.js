'use strict';
import WebTorrent from 'webtorrent-hybrid';
import * as fs from 'fs';
const torrentID = process.argv[2];
let magnet1 = 'magnet:?xt=urn:btih:209c8226b299b308beaf2b9cd3fb49212dbd13ec&dn=Tears+of+Steel&tr=udp%3A%2F%2Fexplodie.org%3A6969&tr=udp%3A%2F%2Ftracker.coppersurfer.tk%3A6969&tr=udp%3A%2F%2Ftracker.empire-js.us%3A1337&tr=udp%3A%2F%2Ftracker.leechers-paradise.org%3A6969&tr=udp%3A%2F%2Ftracker.opentrackr.org%3A1337&tr=wss%3A%2F%2Ftracker.btorrent.xyz&tr=wss%3A%2F%2Ftracker.fastcast.nz&tr=wss%3A%2F%2Ftracker.openwebtorrent.com&ws=https%3A%2F%2Fwebtorrent.io%2Ftorrents%2F&xs=https%3A%2F%2Fwebtorrent.io%2Ftorrents%2Ftears-of-steel.torrent'

console.log('Torrent ID: - \t'+torrentID);

const client = new WebTorrent();

client.add(torrentID, torrent => {
    const files = torrent.files;
    let length = files.length;
    console.log('Number of Files: - \t'+length);

    let interval = setInterval(()=>{
        console.log("Progress: "+(torrent.progress*100).toFixed()+'%')
    }, 2000)

    files.forEach(file => {
        const source = file.createReadStream();
        const destination = fs.createWriteStream(file.name);
        source.on('end', () => {
            console.log('file: \t\t'+ file.name);
            length -= 1;
            if(!length){
                clearInterval(interval);
                process.exit();
            }
        }).pipe(destination)
    })
})

client.seed('/seed-me.txt', function (torrent) {
    console.log('Client is seeding ' + torrent.magnetURI)
})