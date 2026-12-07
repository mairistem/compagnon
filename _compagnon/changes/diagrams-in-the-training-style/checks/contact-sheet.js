// Contact sheet: every diagram of the given files, light and dark, with the books' theme.
// Usage: node contact-sheet.js <out.png> <width> <file relative to the repo>...
// It also writes <out>.html beside the PNG: the page the browser loads to take the screenshot.
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const repo = path.resolve(__dirname, '../../../..');
const [out, width, ...files] = process.argv.slice(2);
let figs = '';
for (const f of files) {
  const t = fs.readFileSync(path.join(repo, f), 'utf8');
  const all = t.match(/<figure class="diagram">[\s\S]*?<\/figure>/g) || [];
  all.forEach((fig, i) => {
    figs += `<h2>${f} #${i + 1}</h2><div class="row"><div class="light cell">${fig}</div><div class="navy cell">${fig}</div></div>`;
  });
}
const html = `<!DOCTYPE html><html class="js"><head><meta charset="utf-8">
<link rel="stylesheet" href="file://${repo}/docs/theme/mairistem.css">
<style>body{margin:0;padding:16px;background:#e9eef0;font-family:'IBM Plex Sans',sans-serif}
h2{font:600 13px sans-serif;margin:14px 0 4px}.row{display:grid;grid-template-columns:${width > 600 ? '1fr 1fr' : '1fr'};gap:12px}
.cell{padding:8px 16px;border-radius:8px}.light{background:#fff}.navy{background:#00394d;color:#fff}</style></head>
<body class="sidebar-hidden">${figs}</body></html>`;
const htmlPath = out.replace(/\.png$/, '.html');
fs.writeFileSync(htmlPath, html);
(async () => {
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: Number(width), height: 800 }, deviceScaleFactor: 1 });
  await p.goto('file://' + htmlPath);
  await p.waitForTimeout(300);
  await p.screenshot({ path: out, fullPage: true });
  await b.close();
})();
