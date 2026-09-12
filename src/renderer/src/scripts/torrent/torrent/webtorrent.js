const WebTorrent = require('webtorrent');

const client = new WebTorrent();
const magnetURI = 'magnet:?xt=urn:btih:...';

client.add(magnetURI, torrent => {
  console.log('Torrent info hash:', torrent.infoHash);

  torrent.files.forEach(file => {
    console.log('Downloading:', file.name);
    file.getBuffer((err, buffer) => {
      if (err) throw err;
      // Buffer kann gespeichert oder weiterverarbeitet werden
    });
  });
});
