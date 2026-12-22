// The page backdrop: kawung petals and the first letters of hanacaraka,
// drawn faint enough that text on top keeps its contrast. Inline SVG so the
// glyphs use the self-hosted Javanese font already loaded by the page.

const NS = 'http://www.w3.org/2000/svg';

/** One kawung flower: four petals with their seed lines around a small diamond. */
function kawung(cx: number, cy: number, scale: number, turn: number): string {
  const petals = [0, 90, 180, 270]
    .map(
      (a) =>
        `<g transform="rotate(${a})"><ellipse cx="0" cy="-16" rx="8.5" ry="14.5"/><path d="M0 -24 V -9"/></g>`,
    )
    .join('');
  return `<g transform="translate(${cx} ${cy}) rotate(${turn}) scale(${scale})">${petals}<rect x="-2.5" y="-2.5" width="5" height="5" transform="rotate(45)"/></g>`;
}

// ha, na, ca, ra, ka
const GLYPHS: [string, number, number, number, number][] = [
  ['\uA9B2', 214, 92, 34, -6],
  ['\uA9A4', 86, 232, 30, 5],
  ['\uA995', 158, 160, 22, -4],
  ['\uA9AB', 318, 138, 26, 7],
  ['\uA98F', 148, 286, 24, -3],
];

export function backdrop(): HTMLElement {
  const wrap = document.createElement('div');
  wrap.className = 'backdrop';
  wrap.setAttribute('aria-hidden', 'true');
  const glyphs = GLYPHS.map(
    ([g, x, y, size, rot]) => `<text x="${x}" y="${y}" font-size="${size}" transform="rotate(${rot} ${x} ${y})">${g}</text>`,
  ).join('');
  wrap.innerHTML = `<svg xmlns="${NS}" focusable="false">
  <defs>
    <pattern id="nawala-doodle" width="360" height="300" patternUnits="userSpaceOnUse">
      <g fill="none" stroke="currentColor" stroke-width="1.3" stroke-opacity="0.13" stroke-linecap="round">
        ${kawung(62, 66, 1, 45)}
        ${kawung(262, 222, 0.78, 45)}
        <path d="M300 34 l6 6 l-6 6 l-6 -6 z M30 150 l5 5 l-5 5 l-5 -5 z"/>
      </g>
      <g fill="currentColor" fill-opacity="0.09" font-family="'Noto Sans Javanese', sans-serif">${glyphs}</g>
    </pattern>
  </defs>
  <rect width="100%" height="100%" fill="url(#nawala-doodle)"/>
</svg>`;
  return wrap;
}
