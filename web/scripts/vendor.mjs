// Copies the OCR worker, engine and language data from node_modules into
// public/vendor so everything is served from this site, never a CDN.
import { cpSync, mkdirSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const web = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const nm = path.join(web, 'node_modules');
const out = path.join(web, 'public', 'vendor');

rmSync(out, { recursive: true, force: true });
mkdirSync(path.join(out, 'tesseract-core'), { recursive: true });
mkdirSync(path.join(out, 'tessdata'), { recursive: true });

cpSync(path.join(nm, 'tesseract.js', 'dist', 'worker.min.js'), path.join(out, 'tesseract-worker.min.js'));
// LSTM-only engines; the worker picks one by WASM feature support.
for (const f of ['tesseract-core-lstm.wasm.js', 'tesseract-core-simd-lstm.wasm.js', 'tesseract-core-relaxedsimd-lstm.wasm.js']) {
  cpSync(path.join(nm, 'tesseract.js-core', f), path.join(out, 'tesseract-core', f));
}
for (const lang of ['eng', 'ind']) {
  cpSync(
    path.join(nm, '@tesseract.js-data', lang, '4.0.0_best_int', `${lang}.traineddata.gz`),
    path.join(out, 'tessdata', `${lang}.traineddata.gz`),
  );
}
console.log('vendor: OCR files copied to public/vendor');
