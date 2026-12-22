// Renders the app icon SVG to the PNG sizes the web manifest needs.
// Usage: npm run icons [path/to/app-icon.svg]  (default: ../docs/brand/app-icon.svg)
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { chromium } from 'playwright-core';
import { chromePath } from './chrome.mjs';

const web = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const source = process.argv[2] ?? path.join(web, '..', 'docs', 'brand', 'app-icon.svg');
const svg = readFileSync(source, 'utf8');
const dataUrl = `data:image/svg+xml;base64,${Buffer.from(svg).toString('base64')}`;

const browser = await chromium.launch({ executablePath: chromePath() });
const page = await browser.newPage();

async function render(file, size, inset) {
  // Maskable icons keep the mark inside the 80% safe zone on the same blue.
  const pad = Math.round(size * inset);
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(
    `<body style="margin:0;background:#1F4E79"><img src="${dataUrl}" style="display:block;width:${size - 2 * pad}px;height:${size - 2 * pad}px;margin:${pad}px"></body>`,
  );
  await page.locator('img').evaluate((img) => img.decode());
  await page.screenshot({ path: path.join(web, 'public', 'icons', file), omitBackground: false });
}

await render('icon-192.png', 192, 0);
await render('icon-512.png', 512, 0);
await render('maskable-512.png', 512, 0.1);
await render('apple-touch-icon.png', 180, 0);
await browser.close();
console.log('icons written to public/icons');
