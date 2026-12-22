// Renders the README images in docs/readme/src/*.html to PNG with local Chrome.
// Usage (from web/): npm run readme
import { readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';
import { chromePath } from './chrome.mjs';

const here = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'docs', 'readme');
const browser = await chromium.launch({ executablePath: chromePath() });
const page = await browser.newPage({ viewport: { width: 1600, height: 900 }, deviceScaleFactor: 1 });
for (const file of readdirSync(path.join(here, 'src')).filter((f) => f.endsWith('.html'))) {
  await page.goto(pathToFileURL(path.join(here, 'src', file)).href);
  await page.evaluate(() => document.fonts.ready);
  const out = path.join(here, file.replace('.html', '.png'));
  await page.screenshot({ path: out });
  console.log('wrote', out);
}
await browser.close();
