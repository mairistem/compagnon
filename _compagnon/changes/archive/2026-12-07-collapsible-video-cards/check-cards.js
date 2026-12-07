// Browser check of the video cards (task 4.1 of collapsible-video-cards).
//
// The Rust test suite has no browser: this script plays and pauses a card's
// video in Chromium, which only a browser can do. Run it on the two books
// built with mdBook, and a directory holding the title cards and one short
// WebM clip (Playwright's Chromium plays no H.264, so every .mp4 request is
// answered with that clip):
//
//   mdbook build docs/en --dest-dir site/en
//   mdbook build docs/fr --dest-dir site/fr
//   node check-cards.js site media screenshots
//
// It prints one line per check and exits with 1 if one fails.
const { chromium } = require('playwright');
const http = require('http');
const fs = require('fs');
const path = require('path');

const [ROOT, MEDIA, SHOTS] = process.argv.slice(2);
const VIDEOS = 'https://mairistem.github.io/compagnon/videos/';
const TYPES = { '.html': 'text/html', '.css': 'text/css', '.js': 'application/javascript', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.json': 'application/json' };

const server = http.createServer((req, res) => {
  const p = decodeURIComponent(req.url.split('?')[0]).replace(/^\/compagnon/, '');
  let f = path.join(ROOT, p);
  if (fs.existsSync(f) && fs.statSync(f).isDirectory()) { f = path.join(f, 'index.html'); }
  if (!fs.existsSync(f)) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { 'Content-Type': TYPES[path.extname(f)] || 'application/octet-stream' });
  fs.createReadStream(f).pipe(res);
}).listen(8767);

let failed = false;
function check(ok, what) {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) { failed = true; }
}

function luminance(color) {
  const [r, g, b] = color.match(/[\d.]+/g).map(Number).map((v) => {
    v /= 255;
    return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
function contrast(a, b) {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

async function serveMedia(context, log) {
  await context.route(`${VIDEOS}*`, async (route) => {
    const name = route.request().url().split('/').pop();
    log.push(name);
    if (name.endsWith('.jpg')) {
      const f = path.join(MEDIA, name);
      return fs.existsSync(f)
        ? route.fulfill({ status: 200, contentType: 'image/jpeg', body: fs.readFileSync(f) })
        : route.fulfill({ status: 404 });
    }
    return route.fulfill({ status: 200, contentType: 'video/webm', body: fs.readFileSync(path.join(MEDIA, 'sample.webm')) });
  });
}

// The summary as the accessibility tree exposes it: role, name, expanded.
// It is the node named by the summary's line that carries an expanded
// state.
async function axSummary(page, summary) {
  const line = (await summary.innerText()).trim();
  const cdp = await page.context().newCDPSession(page);
  const { nodes } = await cdp.send('Accessibility.getFullAXTree');
  await cdp.detach();
  const ax = nodes.find((n) => n.name && n.name.value === line && (n.properties || []).some((p) => p.name === 'expanded'));
  if (!ax) { return { role: undefined, name: undefined, expanded: undefined }; }
  const expanded = ax.properties.find((p) => p.name === 'expanded');
  return { role: ax.role && ax.role.value, name: ax.name.value, expanded: expanded.value.value };
}

(async () => {
  const browser = await chromium.launch();
  const pages = [
    { lang: 'fr', page: 'fr/guides/review-a-plan.html', files: ['compagnon-c5', 'compagnon-c6'], training: 'training.html#5-lire-le-plan' },
    { lang: 'en', page: 'en/guides/build-and-file.html', files: ['compagnon-c7', 'compagnon-c8'], training: 'training.html#7-building' },
  ];
  for (const { lang, page: url, files, training } of pages) {
    console.log(`\n${url}`);
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    const log = [];
    await serveMedia(context, log);
    const page = await context.newPage();
    await page.goto(`http://localhost:8767/compagnon/${url}`, { waitUntil: 'networkidle' });

    // Before play: one title card per card, no video.
    const jpgs = log.filter((n) => n.endsWith('.jpg')).sort();
    check(JSON.stringify(jpgs) === JSON.stringify(files.map((f) => `${f}.jpg`).sort()), `before play, the page requests the title cards ${files.map((f) => f + '.jpg').join(', ')} and no other: ${jpgs.join(', ')}`);
    for (const f of files) {
      const p = path.join(MEDIA, `${f}.jpg`);
      if (fs.existsSync(p)) { console.log(`     ${f}.jpg weighs ${(fs.statSync(p).size / 1024).toFixed(1)} KB`); }
    }
    check(!log.some((n) => n.endsWith('.mp4')), 'before play, no request for any .mp4');

    const card = page.locator('details.video-card').first();
    const summary = card.locator('summary');
    const video = card.locator('video');
    const line = (await summary.innerText()).trim();

    let ax = await axSummary(page, summary);
    check(ax.expanded === false && ax.name === line, `closed, the summary is a collapsed control named “${ax.name}” (${ax.role})`);

    // Keyboard: focus the summary, open with Enter.
    await summary.focus();
    await page.keyboard.press('Enter');
    check(await card.evaluate((d) => d.open), 'Enter opens the card');
    ax = await axSummary(page, summary);
    check(ax.expanded === true, 'open, the summary is exposed as expanded');

    // Focus outline, both themes.
    for (const theme of ['light', 'navy']) {
      await page.evaluate((t) => { document.documentElement.className = document.documentElement.className.replace(/\b(light|navy|coal|ayu|rust)\b/g, '') + ' ' + t; }, theme);
      await summary.focus();
      await page.keyboard.press('Shift+Tab');
      await page.keyboard.press('Tab');
      const o = await summary.evaluate((e) => {
        const s = getComputedStyle(e);
        const bg = getComputedStyle(document.querySelector('.content')).backgroundColor;
        let b = document.querySelector('.content');
        let back = getComputedStyle(document.body).backgroundColor;
        return { style: s.outlineStyle, width: parseFloat(s.outlineWidth), color: s.outlineColor, back: bg !== 'rgba(0, 0, 0, 0)' ? bg : back, focus: e.matches(':focus-visible') };
      });
      check(o.focus && o.style !== 'none' && o.width >= 2 && contrast(o.color, o.back) >= 3, `${theme}: the summary's focus outline shows (${o.style} ${o.width}px, contrast ${contrast(o.color, o.back).toFixed(2)})`);
      if (SHOTS) { await card.screenshot({ path: path.join(SHOTS, `${lang}-${theme}-open-focus.png`) }); }
    }
    await page.evaluate(() => { document.documentElement.className = document.documentElement.className.replace(/\b(navy)\b/g, 'light'); });

    // Tab order once open: summary → player → training link.
    await summary.focus();
    await page.keyboard.press('Tab');
    const onPlayer = await page.evaluate(() => document.activeElement && document.activeElement.tagName);
    check(onPlayer === 'VIDEO', `Tab from the summary goes to the player (${onPlayer})`);
    let reached = '';
    for (let i = 0; i < 12 && !reached.includes('training.html'); i++) {
      await page.keyboard.press('Tab');
      reached = await page.evaluate(() => (document.activeElement && document.activeElement.getAttribute('href')) || '');
    }
    check(reached.endsWith(training), `then to the training link ${reached}`);
    const href = await card.locator(`a[href$="${training}"]`).evaluate((a) => a.href);
    check(href.endsWith(`/compagnon/${lang}/${training}`), `the training link opens ${href}`);

    // Play, then close with a click: paused.
    await video.evaluate((v) => { v.muted = true; return v.play(); });
    await page.waitForTimeout(400);
    check(!(await video.evaluate((v) => v.paused)), 'the video plays');
    check(log.some((n) => n === `${files[0]}.mp4`), `playing requests ${files[0]}.mp4`);
    await summary.click();
    await page.waitForTimeout(200);
    check(await video.evaluate((v) => v.paused), 'closing the card with a click pauses the video');

    // Open with Space, play, close with Enter: paused.
    await summary.focus();
    await page.keyboard.press('Space');
    check(await card.evaluate((d) => d.open), 'Space opens the card');
    await video.evaluate((v) => v.play());
    await page.waitForTimeout(400);
    await summary.focus();
    await page.keyboard.press('Enter');
    await page.waitForTimeout(200);
    check(!(await card.evaluate((d) => d.open)) && (await video.evaluate((v) => v.paused)), 'closing the card from the keyboard pauses the video');
    await context.close();
  }

  // Screenshots of a closed and an open card, both themes, two widths.
  if (SHOTS) {
    for (const theme of ['light', 'navy']) {
      for (const width of [1280, 390]) {
        const context = await browser.newContext({ viewport: { width, height: 900 }, deviceScaleFactor: 2 });
        await context.addInitScript((t) => localStorage.setItem('mdbook-theme', t), theme);
        await serveMedia(context, []);
        const page = await context.newPage();
        await page.goto('http://localhost:8767/compagnon/fr/guides/review-a-plan.html', { waitUntil: 'networkidle' });
        const card = page.locator('details.video-card').first();
        await card.scrollIntoViewIfNeeded();
        const scrolls = await page.evaluate(() => document.documentElement.scrollWidth > innerWidth);
        check(!scrolls, `${theme} ${width}px: no horizontal scroll`);
        await card.screenshot({ path: path.join(SHOTS, `card-${theme}-${width}-closed.png`) });
        await card.locator('summary').click();
        await page.waitForTimeout(300);
        await card.screenshot({ path: path.join(SHOTS, `card-${theme}-${width}-open.png`) });
        await context.close();
      }
    }
  }
  await browser.close();
  server.close();
  console.log(failed ? '\nSome checks failed.' : '\nEvery check passed.');
  process.exit(failed ? 1 : 0);
})();
