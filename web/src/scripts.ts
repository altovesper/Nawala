// ---------------------------------------------------------------------------
// The scripts the playground knows about. A script is enabled when the WASM
// engine lists it in `scripts()` (from `Script::ALL` in the core); one that
// is listed here but not there shows as "menyusul" with the note below.
// ---------------------------------------------------------------------------

export interface ScriptInfo {
  id: 'jawa' | 'sunda' | 'bali';
  /** Short name for the selector. */
  name: string;
  /** Full name for panel headings. */
  label: string;
  /** CSS font-family for the aksara. */
  font: string;
  /** Latin sample shown in the empty state. */
  sample: string;
  /** BCP 47 tag for the aksara text. */
  lang: string;
}

export const SCRIPTS: ScriptInfo[] = [
  { id: 'jawa', name: 'Jawa', label: 'Aksara Jawa', font: "'Noto Sans Javanese', 'Hanken Grotesk', sans-serif", sample: 'Toko Roti Sari', lang: 'jv-Java' },
  { id: 'sunda', name: 'Sunda', label: 'Aksara Sunda', font: "'Noto Sans Sundanese', 'Hanken Grotesk', sans-serif", sample: 'Warung Sunda Asri', lang: 'su-Sund' },
  { id: 'bali', name: 'Bali', label: 'Aksara Bali', font: "'Noto Sans Balinese', 'Hanken Grotesk', sans-serif", sample: 'Laundry Sari Bersih', lang: 'ban-Bali' },
];

export const PENDING_NOTE = 'Aksara yang bertanda menyusul belum ada di inti; hasilnya tidak ditampilkan agar tidak ada keluaran tebakan.';

let available: string[] = ['jawa', 'sunda', 'bali'];

export function setAvailable(ids: string[]): void {
  available = ids;
}

export function isAvailable(id: string): boolean {
  return available.includes(id);
}

const KEY = 'nawala.script';

export function currentScript(): ScriptInfo {
  const saved = localStorage.getItem(KEY);
  const found = SCRIPTS.find((s) => s.id === saved && isAvailable(s.id));
  return found ?? SCRIPTS.find((s) => isAvailable(s.id)) ?? SCRIPTS[0];
}

export function rememberScript(id: string): void {
  localStorage.setItem(KEY, id);
}

type Listener = (script: ScriptInfo) => void;
const listeners = new Set<Listener>();

export function onScriptChange(listener: Listener): void {
  listeners.add(listener);
}

export function chooseScript(id: string): void {
  if (!isAvailable(id)) return;
  rememberScript(id);
  const script = currentScript();
  for (const l of listeners) l(script);
}

/** Tells every picker to repaint, e.g. after the engine reported its scripts. */
export function refreshScripts(): void {
  const script = currentScript();
  for (const l of listeners) l(script);
}
