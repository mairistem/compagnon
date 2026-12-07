// Browser check of the redrawn diagrams, on the built books, the home pages
// and the offline manual: in light and dark, no page scrolls sideways at
// 320 px, every text stays inside its drawing, and every pill holds its text.
// Usage: node check-diagrams.js <build dir holding en/, fr/ and manual.html> <repo>
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const [build, repo] = process.argv.slice(2);
const pages = [];
for (const lang of ['en', 'fr']) {
  for (const f of fs.readdirSync(path.join(build, lang), { recursive: true })) {
    if (!f.endsWith('.html')) continue;
    const t = fs.readFileSync(path.join(build, lang, f), 'utf8');
    if (t.includes('figure class="diagram"')) pages.push({ url: 'file://' + path.join(build, lang, f), book: true });
  }
}
for (const p of ['docs/site/index.html', 'docs/site/fr.html']) pages.push({ url: 'file://' + path.join(repo, p), book: false });
pages.push({ url: 'file://' + path.join(build, 'manual.html'), book: false });
(async () => {
  const browser = await chromium.launch();
  const problems = [];
  let drawings = 0;
  const themes = [false, true], widths = [320, 1280];
  for (const dark of themes) {
    for (const width of widths) {
      const ctx = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: dark ? 'dark' : 'light' });
      await ctx.addInitScript(d => { try { localStorage.setItem('mdbook-theme', d ? 'navy' : 'light'); } catch (e) {} }, dark);
      const page = await ctx.newPage();
      for (const p of pages) {
        await page.goto(p.url);
        const r = await page.evaluate(() => {
          const out = [];
          const doc = document.scrollingElement;
          if (doc.scrollWidth > doc.clientWidth + 1) out.push(`scrolls sideways: ${doc.scrollWidth} > ${doc.clientWidth}`);
          const svgs = [...document.querySelectorAll('figure.diagram svg')];
          svgs.forEach((svg, i) => {
            const vb = svg.viewBox.baseVal;
            for (const t of svg.querySelectorAll('text')) {
              const b = t.getBBox();
              if (b.x < vb.x - 1 || b.y < vb.y - 1 || b.x + b.width > vb.x + vb.width + 1 || b.y + b.height > vb.y + vb.height + 1)
                out.push(`diagram ${i + 1}: "${t.textContent}" leaves the drawing`);
              if (t.classList.contains('pill-text')) {
                // The drawings put each rect.pill right before its text.pill-text.
                const pill = t.previousElementSibling;
                const pb = pill && pill.getBBox();
                if (!pb || b.x < pb.x || b.x + b.width > pb.x + pb.width) out.push(`diagram ${i + 1}: pill "${t.textContent}" overflows`);
              }
            }
          });
          return { out, n: svgs.length };
        });
        drawings += r.n;
        r.out.forEach(o => problems.push(`${dark ? 'dark' : 'light'} ${width}px ${p.url.replace('file://', '')}: ${o}`));
      }
      await ctx.close();
    }
  }
  await browser.close();
  console.log(`${drawings / (themes.length * widths.length)} drawing renderings checked per theme and width`);
  console.log(problems.length ? problems.join('\n') : 'no problem');
})();
