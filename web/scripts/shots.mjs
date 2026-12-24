// Serves dist/, opens it in headless Chrome with a fresh profile, reports
// console output from the first load and writes the showcase screenshots.
// Usage: npm run build && npm run shots [-- --out ../docs/showcase]
import { createServer } from 'node:http';
import { mkdtempSync, readFileSync, rmSync, statSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { chromium } from 'playwright-core';
import { chromePath } from './chrome.mjs';

const web = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const dist = path.join(web, 'dist');
const outArg = process.argv.indexOf('--out');
const out = path.resolve(outArg > 0 ? process.argv[outArg + 1] : path.join(web, '..', 'docs', 'showcase'));
mkdirSync(out, { recursive: true });

const types = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.webmanifest': 'application/manifest+json',
  '.gz': 'application/gzip',
};

const server = createServer((req, res) => {
  const url = new URL(req.url ?? '/', 'http://localhost');
  let file = path.join(dist, decodeURIComponent(url.pathname));
  try {
    if (statSync(file).isDirectory()) file = path.join(file, 'index.html');
    res.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'application/octet-stream' });
    res.end(readFileSync(file));
  } catch {
    res.writeHead(404);
    res.end('not found');
  }
});
await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const base = `http://127.0.0.1:${server.address().port}/`;

const profile = mkdtempSync(path.join(tmpdir(), 'nawala-profile-'));
const context = await chromium.launchPersistentContext(profile, {
  executablePath: chromePath(),
  headless: true,
  viewport: { width: 1440, height: 900 },
  locale: 'id-ID',
});
const page = context.pages()[0] ?? (await context.newPage());
const log = [];
page.on('console', (m) => {
  if (m.type() === 'error' || m.type() === 'warning') log.push(`${m.type()}: ${m.text()}`);
});
page.on('pageerror', (e) => log.push(`pageerror: ${e.message}`));
page.on('requestfailed', (r) => log.push(`requestfailed: ${r.url()} ${r.failure()?.errorText}`));

const shot = (name) => page.screenshot({ path: path.join(out, name) });
const settle = () => page.evaluate(() => document.fonts.ready.then(() => new Promise((r) => setTimeout(r, 250))));

/** A sign photo drawn on a canvas, so no outside image is needed. */
async function testPhoto() {
  const dataUrl = await page.evaluate(async () => {
    await document.fonts.ready;
    const c = document.createElement('canvas');
    c.width = 1600;
    c.height = 1200;
    const g = c.getContext('2d');
    g.fillStyle = '#8f8a80';
    g.fillRect(0, 0, 1600, 1200);
    g.fillStyle = '#7d786f';
    for (let y = 0; y < 1200; y += 60) g.fillRect(0, y, 1600, 2);
    g.fillStyle = '#f4efe4';
    g.fillRect(170, 330, 1260, 420);
    g.strokeStyle = '#2b2b2b';
    g.lineWidth = 10;
    g.strokeRect(170, 330, 1260, 420);
    g.fillStyle = '#1b1b1b';
    g.textAlign = 'center';
    g.font = 'bold 150px Arial, sans-serif';
    g.fillText('TOKO ROTI SARI', 800, 540);
    g.font = '64px Arial, sans-serif';
    g.fillText('Jalan Mawar 12', 800, 680);
    return c.toDataURL('image/png');
  });
  return Buffer.from(dataUrl.split(',')[1], 'base64');
}

/** Hovers a segment without scrolling the page away from the top. */
async function hoverAtTop(selector, n) {
  await page.evaluate(() => window.scrollTo(0, 0));
  const box = await page.locator(selector).nth(n).boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
}

async function waitFor(selector, timeout = 60000) {
  await page.waitForSelector(selector, { timeout });
}

// ---- Desktop 1440 x 900, first load in a fresh profile ----
await page.goto(`${base}#tulis`);
await waitFor('.lontar .seg');
await settle();
const firstLoad = [...log];

// Show both e choices: "Sate" is taling, "Slamet" stays pepet.
await page.locator('#view-tulis tr[data-word] button', { hasText: 'taling' }).first().click();
await page.waitForFunction(() => document.querySelector('#view-tulis tr[data-word] [aria-checked="true"]')?.textContent === 'taling');
await hoverAtTop('#view-tulis .lontar .seg', 2);
await settle();
await shot('web-tulis.png');

await page.goto(`${base}#baca`);
await page.locator('#view-baca button', { hasText: 'Tempel contoh' }).click();
await waitFor('#view-baca .reading .seg');
await hoverAtTop('#view-baca .reading .seg', 1);
await settle();
await shot('web-baca.png');

await page.goto(`${base}#periksa`);
await page.locator('#view-periksa button', { hasText: 'Tempel contoh' }).click();
await waitFor('#view-periksa .finding-row');
await hoverAtTop('#view-periksa .finding-row', 0);
await settle();
await shot('web-periksa.png');
const before = await page.locator('#view-periksa .finding-row').count();
await page.locator('#view-periksa button', { hasText: 'Terapkan semua' }).click();
await page.waitForFunction((n) => document.querySelectorAll('#view-periksa .finding-row').length < n, before);
console.log(`periksa: ${before} findings, ${await page.locator('#view-periksa .finding-row').count()} left after safe fixes`);

// Bali, to show the other scripts are live.
await page.goto(`${base}#tulis`);
await page.locator('#view-tulis [role="radio"]', { hasText: 'Bali' }).click();
await page.locator('#view-tulis textarea').fill('Laundry Sari Bersih');
await page.waitForFunction(() => document.querySelector('#view-tulis .lontar')?.getAttribute('lang') === 'ban-Bali');
await page.evaluate(() => window.scrollTo(0, 0));
await settle();
await shot('web-tulis-bali.png');
await page.locator('#view-tulis [role="radio"]', { hasText: 'Jawa' }).click();

await page.goto(`${base}#panduan`);
await settle();
await shot('web-panduan.png');

// Landing and the research report.
await page.goto(`${base}#`);
await page.waitForFunction(() => document.querySelector('#view-beranda .leaf-state')?.textContent !== '');
await page.waitForFunction(() => document.querySelector('#view-beranda .pipe-value.is-aksara') !== null);
// Let the leaves finish dropping onto their cords.
await page.waitForFunction(() => document.getAnimations().every((a) => a.playState === 'finished' || a.effect?.getTiming().iterations === Infinity));
await settle();
await shot('web-beranda.png');
await page.evaluate(() => document.querySelector('#bukti .report-figs')?.scrollIntoView({ block: 'start' }));
await page.evaluate(() => window.scrollBy(0, -40));
await settle();
await shot('web-bukti.png');
await page.evaluate(() => document.getElementById('cara')?.scrollIntoView({ block: 'start' }));
await settle();
await shot('web-cara.png');
await page.goto(`${base}#riset`);
await settle();
await shot('web-riset.png');
await page.evaluate(() => document.getElementById('riset-hasil')?.scrollIntoView({ block: 'start' }));
await settle();
await shot('web-riset-hasil.png');

const photo = await testPhoto();
await page.goto(`${base}#kamera`);
await page.setInputFiles('#kamera-foto', { name: 'papan.png', mimeType: 'image/png', buffer: photo });
await waitFor('#view-kamera .line-aksara', 120000);
await settle();
await shot('web-kamera.png');
// Tapping the overlay opens that line in Tulis.
const stageBox = await page.locator('#view-kamera canvas').boundingBox();
await page.mouse.click(stageBox.x + stageBox.width / 2, stageBox.y + stageBox.height * 0.405);
await page.waitForFunction(() => location.hash === '#tulis');
console.log(`tap on overlay opened Tulis with: ${await page.locator('#view-tulis textarea').inputValue()}`);
// "/" focuses the input.
await page.locator('body').click({ position: { x: 5, y: 300 } });
await page.keyboard.press('/');
console.log(`"/" focuses input: ${await page.evaluate(() => document.activeElement?.tagName === 'TEXTAREA')}`);

// Offline: the service worker must serve the shell, engine and fonts.
const cached = await page.evaluate(async () => {
  await navigator.serviceWorker.ready;
  const names = await caches.keys();
  let n = 0;
  for (const name of names) n += (await (await caches.open(name)).keys()).length;
  return { names, n };
});
await page.evaluate(() => {
  location.hash = '#tulis';
});
await context.setOffline(true);
await page.reload();
await waitFor('.lontar .seg', 15000);
const offlineOk = await page.locator('.offline-note').isVisible();
await context.setOffline(false);
console.log(`service worker caches: ${cached.names.join(', ')} (${cached.n} entries); offline reload ok, offline note shown: ${offlineOk}`);

// Other desktop widths, for checking only.
for (const width of [1024, 1280]) {
  await page.setViewportSize({ width, height: 800 });
  await page.goto(`${base}#tulis`);
  await waitFor('.lontar .seg');
  await settle();
  await page.screenshot({ path: path.join(tmpdir(), `nawala-tulis-${width}.png`) });
}
await context.close();

// ---- Phone 390 x 844 ----
const browser = await chromium.launch({ executablePath: chromePath(), headless: true });
const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, locale: 'id-ID' });
const p = await phone.newPage();
p.on('pageerror', (e) => log.push(`phone pageerror: ${e.message}`));
p.on('console', (m) => {
  if (m.type() === 'error' || m.type() === 'warning') log.push(`phone ${m.type()}: ${m.text()}`);
});
await p.goto(`${base}#`);
await p.waitForFunction(() => document.querySelector('#view-beranda .leaf-state')?.textContent !== '');
await p.evaluate(() => document.fonts.ready.then(() => new Promise((r) => setTimeout(r, 900))));
await p.screenshot({ path: path.join(out, 'mobile-beranda.png') });
await p.goto(`${base}#riset`);
await p.evaluate(() => document.fonts.ready);
await p.screenshot({ path: path.join(out, 'mobile-riset.png') });
await p.goto(`${base}#tulis`);
await p.waitForSelector('.lontar .seg');
await p.evaluate(() => document.fonts.ready);
await p.screenshot({ path: path.join(out, 'mobile-tulis.png') });
await p.goto(`${base}#kamera`);
await p.setInputFiles('#kamera-foto', { name: 'papan.png', mimeType: 'image/png', buffer: photo });
await p.waitForSelector('#view-kamera .line-aksara', { timeout: 120000 });
await p.evaluate(() => document.fonts.ready.then(() => new Promise((r) => setTimeout(r, 250))));
await p.screenshot({ path: path.join(out, 'mobile-kamera.png') });
await p.goto(`${base}#panduan`);
await p.evaluate(() => document.fonts.ready);
await p.screenshot({ path: path.join(out, 'mobile-panduan.png') });
await browser.close();
server.close();
rmSync(profile, { recursive: true, force: true });

console.log(`first load console (fresh profile): ${firstLoad.length ? '\n  ' + firstLoad.join('\n  ') : 'clean'}`);
console.log(`whole run: ${log.length ? '\n  ' + log.join('\n  ') : 'clean'}`);
console.log(`screenshots in ${out}`);
