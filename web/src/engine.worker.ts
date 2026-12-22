// Runs the Rust core off the main thread so typing never waits on it.
import init, { check, fix_all, fix_one, read, scripts, transliterate, version } from './wasm/nawala_wasm.js';

type Request =
  | { id: number; op: 'hello' }
  | { id: number; op: 'transliterate'; input: string; options: unknown }
  | { id: number; op: 'read'; input: string; script: string }
  | { id: number; op: 'check'; input: string; script: string }
  | { id: number; op: 'fixOne'; input: string; script: string; index: number }
  | { id: number; op: 'fixAll'; input: string; script: string };

const ready = init();

self.onmessage = async (event: MessageEvent<Request>) => {
  const msg = event.data;
  try {
    await ready;
    let result: unknown;
    switch (msg.op) {
      case 'hello':
        result = { version: version(), scripts: scripts() };
        break;
      case 'transliterate':
        result = transliterate(msg.input, msg.options);
        break;
      case 'read':
        result = read(msg.input, msg.script);
        break;
      case 'check':
        result = check(msg.input, msg.script);
        break;
      case 'fixOne':
        result = fix_one(msg.input, msg.script, msg.index);
        break;
      case 'fixAll':
        result = fix_all(msg.input, msg.script);
        break;
    }
    postMessage({ id: msg.id, ok: true, result });
  } catch (error) {
    postMessage({ id: msg.id, ok: false, error: error instanceof Error ? error.message : String(error) });
  }
};
