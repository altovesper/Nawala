// Linked highlighting between Latin and aksara, driven by segment ranges.
import type { Segment, Span } from './types';

/**
 * Splits `text` into spans, one per segment, with `data-seg` set to the
 * segment index. Text outside any segment stays plain. `classFor` can add
 * classes to a span (for example to mark an ambiguous e).
 */
export function segmentSpans(
  text: string,
  segments: Segment[],
  side: 'latin' | 'aksara',
  classFor?: (span: Span) => string[],
): DocumentFragment {
  const frag = document.createDocumentFragment();
  const order = segments
    .map((s, i) => ({ span: s[side], i }))
    .filter(({ span }) => span.end > span.start)
    .sort((a, b) => a.span.start - b.span.start);
  let at = 0;
  for (const { span, i } of order) {
    if (span.start < at) continue; // overlapping range: keep the first
    if (span.start > at) frag.append(text.slice(at, span.start));
    const el = document.createElement('span');
    el.className = ['seg', ...(classFor?.(span) ?? [])].join(' ');
    el.dataset.seg = String(i);
    el.textContent = text.slice(span.start, span.end);
    frag.append(el);
    at = span.end;
  }
  if (at < text.length) frag.append(text.slice(at));
  return frag;
}

/** Index of the segment whose range on `side` holds the caret at `pos`. */
export function segmentAt(segments: Segment[], side: 'latin' | 'aksara', pos: number): number | null {
  let fallback: number | null = null;
  for (let i = 0; i < segments.length; i++) {
    const { start, end } = segments[i][side];
    if (pos >= start && pos < end) return i;
    if (pos === end) fallback = i;
  }
  return fallback;
}

/**
 * Keeps one segment active across everything inside `root`: hovering or
 * focusing any `[data-seg]` lights up every element with the same index.
 */
export class Linker {
  private active: string | null = null;

  constructor(
    private readonly root: HTMLElement,
    private readonly onChange?: (index: number | null) => void,
  ) {
    root.addEventListener('pointerover', (e) => {
      const seg = (e.target as Element).closest?.('[data-seg]');
      if (seg instanceof HTMLElement && !seg.closest('.mirror')) this.set(Number(seg.dataset.seg));
    });
    root.addEventListener('pointerleave', () => this.set(null));
  }

  set(index: number | null): void {
    const next = index === null ? null : String(index);
    if (next === this.active) return;
    this.active = next;
    for (const el of this.root.querySelectorAll('.seg.is-active')) el.classList.remove('is-active');
    if (next !== null) {
      for (const el of this.root.querySelectorAll(`[data-seg="${next}"]`)) el.classList.add('is-active');
    }
    this.onChange?.(index);
  }

  /** Re-applies the active class after the spans were rebuilt. */
  refresh(): void {
    const current = this.active;
    this.active = null;
    this.set(current === null ? null : Number(current));
  }
}

/**
 * A textarea with a mirror layer underneath that holds the same text split
 * into segment spans, so the input itself can show highlights.
 */
export class Editor {
  readonly el: HTMLDivElement;
  readonly textarea: HTMLTextAreaElement;
  private readonly mirror: HTMLDivElement;
  private segments: Segment[] = [];
  private side: 'latin' | 'aksara' = 'latin';

  constructor(opts: { label: string; placeholder: string; aksara?: boolean; value?: string; linker: () => Linker | null }) {
    this.el = document.createElement('div');
    this.el.className = opts.aksara ? 'editor is-aksara' : 'editor';
    this.mirror = document.createElement('div');
    this.mirror.className = 'mirror';
    this.mirror.setAttribute('aria-hidden', 'true');
    this.textarea = document.createElement('textarea');
    this.textarea.setAttribute('aria-label', opts.label);
    this.textarea.placeholder = opts.placeholder;
    this.textarea.spellcheck = false;
    this.textarea.autocomplete = 'off';
    this.textarea.setAttribute('autocapitalize', 'off');
    this.textarea.value = opts.value ?? '';
    this.el.append(this.mirror, this.textarea);

    this.textarea.addEventListener('scroll', () => {
      this.mirror.scrollTop = this.textarea.scrollTop;
    });
    this.textarea.addEventListener('pointermove', (e) => {
      const hit = document
        .elementsFromPoint(e.clientX, e.clientY)
        .find((el) => el instanceof HTMLElement && el.dataset.seg !== undefined && this.mirror.contains(el));
      opts.linker()?.set(hit instanceof HTMLElement ? Number(hit.dataset.seg) : null);
    });
    const caret = () => {
      if (document.activeElement !== this.textarea) return;
      opts.linker()?.set(segmentAt(this.segments, this.side, this.textarea.selectionStart));
    };
    document.addEventListener('selectionchange', caret);
    this.textarea.addEventListener('keyup', caret);
  }

  get value(): string {
    return this.textarea.value;
  }

  set value(v: string) {
    this.textarea.value = v;
  }

  /** Rebuilds the mirror for the current text. */
  paint(segments: Segment[], side: 'latin' | 'aksara', classFor?: (span: Span) => string[]): void {
    this.segments = segments;
    this.side = side;
    const frag = segmentSpans(this.textarea.value, segments, side, classFor);
    // A trailing newline needs a character after it to take up a line.
    frag.append('\u200b');
    this.mirror.replaceChildren(frag);
    this.mirror.scrollTop = this.textarea.scrollTop;
  }
}
