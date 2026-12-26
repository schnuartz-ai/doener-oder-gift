// Schreibt die vollständige Spielversion inkl. Schriftlizenzen in eine HTML-Datei.
const fs = require('node:fs');
const path = require('node:path');
const read = (file, encoding = 'utf8') => fs.readFileSync(path.join(__dirname, file), encoding);
const mime = { '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };
const destination = process.argv[2] || path.join(__dirname, 'Platz-da.html');

const page = read('index.html')
  .replace(/\s*<a class="key round home".*?<\/a>/, '')
  .replace('<link rel="stylesheet" href="spiel.css">', () => `<style>\n${read('spiel.css')}\n</style>`)
  .replace(/\s*<script defer src="[^"]+"><\/script>/g, '')
  .replace(/(?:bilder|schriften)\/[\w-]+\.(?:png|svg|woff2)/g, file =>
    `data:${mime[path.extname(file)]};base64,${read(file, 'base64')}`)
  .replace('</body>', () => `<script>\n${read('raetsel.js')}\n${read('spiel.js')}\n</script>
<!-- Schriftlizenzen
${read('schriften/Lilita-OFL.txt')}
${read('schriften/Nunito-OFL.txt')}
-->
</body>`);

fs.writeFileSync(destination, page, { flag: 'wx' });
console.log(path.resolve(destination));
