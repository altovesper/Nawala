import { createElement, type IconNode } from 'lucide';

type Child = Node | string | null | undefined | false;

/** Small element builder; `on*` keys that are functions become listeners. */
export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Record<string, unknown> = {},
  ...children: (Child | Child[])[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (value === null || value === undefined || value === false) continue;
    if (key.startsWith('on') && typeof value === 'function') {
      el.addEventListener(key.slice(2).toLowerCase(), value as EventListener);
    } else if (key === 'class') {
      el.className = String(value);
    } else if (value === true) {
      el.setAttribute(key, '');
    } else {
      el.setAttribute(key, String(value));
    }
  }
  for (const child of children.flat()) {
    if (child === null || child === undefined || child === false) continue;
    el.append(child);
  }
  return el;
}

/** A Lucide icon as inline SVG, hidden from assistive tech. */
export function icon(node: IconNode, size = 18): SVGElement {
  const svg = createElement(node);
  svg.setAttribute('width', String(size));
  svg.setAttribute('height', String(size));
  svg.setAttribute('stroke-width', '1.75');
  svg.setAttribute('aria-hidden', 'true');
  svg.classList.add('icon');
  return svg;
}

export function clear(el: Element): void {
  el.replaceChildren();
}

const number = new Intl.NumberFormat('id-ID');

/** Indonesian number format: 1.204 */
export function fmt(n: number): string {
  return number.format(n);
}

/** 5-row pagination footer. Returns the slice and a footer element. */
export function paginate<T>(items: T[], page: number, onPage: (page: number) => void, perPage = 5) {
  const pages = Math.max(1, Math.ceil(items.length / perPage));
  const current = Math.min(Math.max(1, page), pages);
  const slice = items.slice((current - 1) * perPage, current * perPage);
  const first = items.length === 0 ? 0 : (current - 1) * perPage + 1;
  const last = (current - 1) * perPage + slice.length;
  const footer = h(
    'div',
    { class: 'pager' },
    h('span', { class: 'pager-count' }, `${fmt(first)}–${fmt(last)} dari ${fmt(items.length)}`),
    h(
      'span',
      { class: 'pager-buttons' },
      h('button', { class: 'btn btn-quiet', type: 'button', disabled: current <= 1, onclick: () => onPage(current - 1) }, 'Sebelumnya'),
      h('span', { class: 'pager-page' }, `${fmt(current)} / ${fmt(pages)}`),
      h('button', { class: 'btn btn-quiet', type: 'button', disabled: current >= pages, onclick: () => onPage(current + 1) }, 'Berikutnya'),
    ),
  );
  return { slice, footer, pages, current };
}

/** replaceChildren that skips null and false. */
export function fill(el: Element, ...children: (Node | string | null | undefined | false)[]): void {
  el.replaceChildren(...children.filter((c): c is Node | string => c !== null && c !== undefined && c !== false));
}
