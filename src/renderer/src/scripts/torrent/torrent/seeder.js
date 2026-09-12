const input = document.querySelector('input[type=file]');
const client = new WebTorrent();

input.addEventListener('change', () => {
  client.seed(input.files[0], torrent => {
    console.log('Magnet URI:', torrent.magnetURI);
  });
});
