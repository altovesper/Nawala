// Builds the Rust core for the browser and writes the JS bindings to src/wasm.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const web = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const root = path.dirname(web);

function run(cmd, args) {
  const r = spawnSync(cmd, args, { cwd: root, stdio: 'inherit' });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

run('cargo', ['build', '-p', 'nawala-wasm', '--target', 'wasm32-unknown-unknown', '--release', '--locked']);
const wasm = path.join(root, 'target', 'wasm32-unknown-unknown', 'release', 'nawala_wasm.wasm');
if (!existsSync(wasm)) {
  console.error(`missing ${wasm}`);
  process.exit(1);
}
// wasm-bindgen-cli must match the wasm-bindgen crate version (0.2.130).
run('wasm-bindgen', ['--target', 'web', '--out-dir', path.join(web, 'src', 'wasm'), wasm]);
