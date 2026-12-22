// On-device OCR for Latin text. Tesseract runs in its own Web Worker; every
// file it needs (worker, engine, language data) is served from this site.
import type { Worker as TesseractWorker } from 'tesseract.js';

export interface OcrLine {
  text: string;
  confidence: number;
  /** Bounding box in the pixels of the image that was recognised. */
  box: { x: number; y: number; w: number; h: number };
}

export type Progress = (stage: 'download' | 'init', fraction: number) => void;

let worker: Promise<TesseractWorker> | null = null;
let listener: Progress | null = null;

function vendor(path: string): string {
  return new URL(`vendor/${path}`, document.baseURI).href;
}

/** Starts the OCR worker once. Progress goes to the latest listener. */
export function loadOcr(onProgress: Progress): Promise<TesseractWorker> {
  listener = onProgress;
  worker ??= import('tesseract.js')
    .then(({ createWorker, OEM }) =>
      createWorker(['eng', 'ind'], OEM.LSTM_ONLY, {
        workerPath: vendor('tesseract-worker.min.js'),
        corePath: vendor('tesseract-core'),
        langPath: vendor('tessdata'),
        workerBlobURL: false,
        gzip: true,
        logger: (m: { status: string; progress: number }) => {
          if (m.status.startsWith('loading language')) listener?.('download', m.progress);
          else if (m.status.startsWith('initializ')) listener?.('init', m.progress);
        },
        errorHandler: () => {
          /* surfaced through the rejected promise instead */
        },
      }),
    )
    .catch((error: unknown) => {
      worker = null;
      throw error;
    });
  return worker;
}

/** Keeps only lines that look like real words. */
export function cleanLine(text: string): string | null {
  const cleaned = text
    .replace(/[^\p{L}\p{N}\s.,'’-]/gu, ' ')
    .replace(/\s+/g, ' ')
    .trim();
  return /\p{L}{2,}/u.test(cleaned) ? cleaned : null;
}

async function pass(w: TesseractWorker, image: HTMLCanvasElement): Promise<OcrLine[]> {
  const { data } = await w.recognize(image, {}, { blocks: true, text: false });
  const lines: OcrLine[] = [];
  for (const block of data.blocks ?? []) {
    for (const para of block.paragraphs) {
      for (const line of para.lines) {
        const text = cleanLine(line.text);
        if (!text || line.confidence < 50) continue;
        const { x0, y0, x1, y1 } = line.bbox;
        lines.push({ text, confidence: line.confidence, box: { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } });
      }
    }
  }
  return lines;
}

/**
 * Recognises Latin lines. Tesseract tends to drop a small line that sits
 * under a much larger one (a shop name above its address), so with
 * `passes = 2` the lines already found are painted over with the colour
 * around them and the image is read once more.
 */
export async function recognize(image: HTMLCanvasElement, passes = 1): Promise<OcrLine[]> {
  const w = await (worker ?? Promise.reject(new Error('OCR not loaded')));
  const lines = await pass(w, image);
  if (passes < 2 || lines.length === 0) return lines;
  const ctx = image.getContext('2d', { willReadFrequently: true });
  if (!ctx) return lines;
  for (const { box } of lines) {
    const sx = Math.max(0, Math.round(box.x) - 3);
    const sy = Math.max(0, Math.round(box.y) - 3);
    const [r, g, b] = ctx.getImageData(sx, sy, 1, 1).data;
    ctx.fillStyle = `rgb(${r}, ${g}, ${b})`;
    ctx.fillRect(box.x - 2, box.y - 2, box.w + 4, box.h + 4);
  }
  const more = await pass(w, image);
  const overlaps = (a: OcrLine['box'], b: OcrLine['box']) =>
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
  for (const line of more) {
    if (!lines.some((l) => overlaps(l.box, line.box))) lines.push(line);
  }
  return lines.sort((a, b) => a.box.y - b.box.y);
}

/** Mean luma (0 to 255) of an image, sampled small. */
export function luminance(source: CanvasImageSource): number {
  const c = document.createElement('canvas');
  c.width = 32;
  c.height = 24;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  if (!ctx) return 255;
  ctx.drawImage(source, 0, 0, 32, 24);
  const px = ctx.getImageData(0, 0, 32, 24).data;
  let sum = 0;
  for (let i = 0; i < px.length; i += 4) sum += 0.2126 * px[i] + 0.7152 * px[i + 1] + 0.0722 * px[i + 2];
  return sum / (px.length / 4);
}
