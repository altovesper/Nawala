// Main-thread client for the WASM engine worker.
import type { Finding, Reading, TransliterateOptions, Transliteration } from './types';

interface Pending {
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}

let worker: Worker | null = null;
let nextId = 1;
const pending = new Map<number, Pending>();

function call<T>(message: Record<string, unknown>): Promise<T> {
  if (!worker) {
    worker = new Worker(new URL('./engine.worker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (event: MessageEvent<{ id: number; ok: boolean; result?: unknown; error?: string }>) => {
      const { id, ok, result, error } = event.data;
      const p = pending.get(id);
      if (!p) return;
      pending.delete(id);
      if (ok) p.resolve(result);
      else p.reject(new Error(error ?? 'unknown engine error'));
    };
    worker.onerror = (event) => {
      event.preventDefault();
      const error = new Error(event.message || 'engine worker failed to start');
      for (const p of pending.values()) p.reject(error);
      pending.clear();
      worker = null;
    };
  }
  const id = nextId++;
  const w = worker;
  return new Promise<T>((resolve, reject) => {
    pending.set(id, { resolve: resolve as (v: unknown) => void, reject });
    w.postMessage({ id, ...message });
  });
}

export interface EngineInfo {
  version: string;
  scripts: string[];
}

let hello: Promise<EngineInfo> | null = null;

/** Loads the engine once; resolves with its version and supported scripts. */
export function engineReady(): Promise<EngineInfo> {
  hello ??= call<EngineInfo>({ op: 'hello' }).catch((error: unknown) => {
    hello = null;
    throw error;
  });
  return hello;
}

export function transliterate(input: string, options: TransliterateOptions): Promise<Transliteration> {
  return call<Transliteration>({ op: 'transliterate', input, options });
}

export function read(input: string, script: string): Promise<Reading> {
  return call<Reading>({ op: 'read', input, script });
}

// ---------------------------------------------------------------------------
// Checker (Periksa). The core is gaining `check(input, script)` and
// `apply_safe_fixes`; once the bindings expose them, set CHECKER_AVAILABLE
// to true and route these two through the worker like `read` above.
// ---------------------------------------------------------------------------

export const CHECKER_AVAILABLE = false;

export function check(input: string, script: string): Promise<Finding[]> {
  return Promise.reject(new Error(`checker not available yet (${script}, ${input.length} chars)`));
}

export function applySafeFixes(input: string, script: string): Promise<string> {
  return Promise.reject(new Error(`checker not available yet (${script}, ${input.length} chars)`));
}
