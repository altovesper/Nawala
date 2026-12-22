import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { defineConfig, type Plugin } from 'vite';

/** Every file under dir, as paths relative to dir with forward slashes. */
function walk(dir: string, base = dir): string[] {
  return readdirSync(dir).flatMap((name) => {
    const full = path.join(dir, name);
    return statSync(full).isDirectory() ? walk(full, base) : [path.relative(base, full).split(path.sep).join('/')];
  });
}

/**
 * Writes dist/sw.js with the list of files to precache. The OCR engine and
 * language data (about 8 MB per visit: one engine build plus two languages) are cached on first use instead, so opening
 * the playground does not download them.
 */
function serviceWorker(): Plugin {
  let outDir = 'dist';
  return {
    name: 'nawala-sw',
    apply: 'build',
    configResolved(config) {
      outDir = path.resolve(config.root, config.build.outDir);
    },
    closeBundle() {
      const files = walk(outDir).filter(
        (f) => f !== 'sw.js' && !f.endsWith('.map') && !f.startsWith('vendor/tessdata/') && !f.startsWith('vendor/tesseract-core/'),
      );
      const hash = createHash('sha256');
      for (const f of files) hash.update(f).update(readFileSync(path.join(outDir, f)));
      const template = readFileSync(path.resolve('src/sw-template.js'), 'utf8');
      const sw = template
        .replace('__VERSION__', hash.digest('hex').slice(0, 12))
        .replace('__PRECACHE__', JSON.stringify(['./', ...files.filter((f) => f !== 'index.html')]));
      writeFileSync(path.join(outDir, 'sw.js'), sw);
    },
  };
}

export default defineConfig({
  base: './',
  build: {
    target: 'es2022',
    assetsInlineLimit: 0,
    chunkSizeWarningLimit: 600,
  },
  worker: { format: 'es' },
  plugins: [serviceWorker()],
});
