// Kamera: live OCR of Latin text with the aksara drawn over each line.
import { ArrowUpRight, Camera, CameraOff, CircleAlert, ImageUp, LoaderCircle, RefreshCw, ScanText, SunDim, Video } from 'lucide';
import { transliterate } from '../engine';
import { fill, fmt, h, icon, paginate } from '../dom';
import { loadOcr, luminance, recognize, type OcrLine } from '../ocr';
import { currentScript, onScriptChange } from '../scripts';
import type { Transliteration } from '../types';

interface Line extends OcrLine {
  aksara: Transliteration | null;
}

type Mode = 'idle' | 'starting' | 'denied' | 'nocamera' | 'insecure' | 'live' | 'photo' | 'error';
type Hint = 'none' | 'loading' | 'reading' | 'dark' | 'empty' | 'found';

const FRAME_MS = 700;
const MAX_SIDE = 1280;
const DARK = 45;

export function kameraView(open: (text: string) => void): { el: HTMLElement; enter: () => void; leave: () => void } {
  let mode: Mode = 'idle';
  let hint: Hint = 'none';
  let progress = 0;
  let progressLabel = '';
  let errorText = '';
  let lines: Line[] = [];
  let source = { w: 0, h: 0 };
  let stream: MediaStream | null = null;
  let timer = 0;
  let page = 1;
  let photoUrl: string | null = null;
  let hasCamera: boolean | null = null;

  const video = h('video', { playsinline: true, muted: true, autoplay: true, 'aria-label': 'Pratinjau kamera' });
  video.muted = true;
  const img = h('img', { alt: 'Foto yang diunggah' });
  const canvas = h('canvas', { 'aria-label': 'Aksara di atas tulisan; ketuk satu baris untuk membukanya di Tulis', role: 'img' });
  const overlay = h('div', { class: 'stage-state' });
  const bar = h('div', { class: 'stage-bar', role: 'status', 'aria-live': 'polite' });
  const stage = h('div', { class: 'stage' }, video, img, canvas, overlay, bar);
  const file = h('input', { type: 'file', accept: 'image/*', class: 'sr-only', id: 'kamera-foto', tabindex: '-1' });
  const startBtn = h('button', { class: 'btn btn-primary', type: 'button' });
  const uploadBtn = h('button', { class: 'btn', type: 'button', onclick: () => file.click() }, icon(ImageUp, 16), 'Unggah foto');
  const listPanel = h('section', { class: 'panel lines', 'aria-label': 'Baris terbaca' });

  const el = h(
    'div',
    { class: 'view', id: 'view-kamera' },
    h(
      'header',
      { class: 'view-head' },
      h(
        'div',
        {},
        h('span', { class: 'eyebrow' }, 'Kamera · di ponsel'),
        h('h1', {}, 'Arahkan ke papan, aksaranya ', h('em', {}, 'menempel'), '.'),
        h('p', { class: 'lede' }, 'Potret papan toko atau nama jalan. Aksaranya ditempel tepat di atas tulisan Latin, lalu ketuk satu baris untuk membukanya di Tulis. Foto tidak pernah keluar dari perangkatmu.'),
      ),
    ),
    h('div', { class: 'camera' }, h('div', {}, stage, h('div', { class: 'camera-actions' }, startBtn, uploadBtn, file)), listPanel),
  );

  // ---------- drawing ----------

  /** Maps source pixels to canvas CSS pixels for cover (video) or contain (photo). */
  function transform() {
    const W = canvas.clientWidth;
    const H = canvas.clientHeight;
    if (!source.w || !source.h) return { s: 1, dx: 0, dy: 0 };
    const s = mode === 'live' ? Math.max(W / source.w, H / source.h) : Math.min(W / source.w, H / source.h);
    return { s, dx: (W - source.w * s) / 2, dy: (H - source.h * s) / 2 };
  }

  function draw(): void {
    const dpr = window.devicePixelRatio || 1;
    const W = canvas.clientWidth;
    const H = canvas.clientHeight;
    canvas.width = Math.round(W * dpr);
    canvas.height = Math.round(H * dpr);
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, W, H);
    const { s, dx, dy } = transform();
    const font = currentScript().font;
    for (const line of lines) {
      if (!line.aksara?.text) continue;
      const x = line.box.x * s + dx;
      const y = line.box.y * s + dy;
      const w = line.box.w * s;
      const bh = Math.max(line.box.h * s, 28);
      let size = bh * 0.62;
      ctx.font = `${size}px ${font}`;
      const tw = ctx.measureText(line.aksara.text).width;
      if (tw > w * 1.6) {
        size *= (w * 1.6) / tw;
        ctx.font = `${size}px ${font}`;
      }
      const textW = ctx.measureText(line.aksara.text).width;
      // A little lontar sticker: leaf fill, ink edge, soga shadow and two
      // string holes. Opaque so it reads on any photo behind it.
      const pad = bh * 0.18;
      const top = y - pad;
      const tall = bh + pad * 2;
      const holes = tall * 0.42;
      const boxW = Math.max(w, textW + size * 0.6 + holes * 2);
      const bx = x + w / 2 - boxW / 2;
      const radius = Math.min(6, tall * 0.14);
      const off = Math.max(3, Math.min(6, tall * 0.08));
      const pasti = line.aksara.confidence === 'pasti';
      ctx.fillStyle = '#7B4A26';
      ctx.beginPath();
      ctx.roundRect(bx + off, top + off, boxW, tall, radius);
      ctx.fill();
      ctx.fillStyle = '#FBF5E6';
      ctx.beginPath();
      ctx.roundRect(bx, top, boxW, tall, radius);
      ctx.fill();
      ctx.lineWidth = 2;
      ctx.strokeStyle = pasti ? '#231E19' : '#8C5A00';
      ctx.setLineDash(pasti ? [] : [6, 4]);
      ctx.beginPath();
      ctx.roundRect(bx + 1, top + 1, boxW - 2, tall - 2, Math.max(0, radius - 1));
      ctx.stroke();
      ctx.setLineDash([]);
      const hole = Math.max(2, Math.min(4, tall * 0.06));
      ctx.lineWidth = 1.5;
      ctx.strokeStyle = '#231E19';
      ctx.fillStyle = '#7B4A26';
      for (const hx of [bx + holes * 0.38, bx + holes * 0.38 + hole * 3]) {
        ctx.beginPath();
        ctx.arc(hx, top + tall / 2, hole, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      }
      ctx.fillStyle = '#231E19';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(line.aksara.text, x + w / 2, y + bh / 2);
    }
  }

  function lineAt(clientX: number, clientY: number): Line | null {
    const r = canvas.getBoundingClientRect();
    const { s, dx, dy } = transform();
    const px = (clientX - r.left - dx) / s;
    const py = (clientY - r.top - dy) / s;
    const slack = 12 / s;
    return (
      lines.find((l) => px >= l.box.x - slack && px <= l.box.x + l.box.w + slack && py >= l.box.y - slack && py <= l.box.y + l.box.h + slack) ?? null
    );
  }

  canvas.addEventListener('click', (e) => {
    const line = lineAt(e.clientX, e.clientY);
    if (line) open(line.text);
  });
  new ResizeObserver(() => draw()).observe(stage);

  // ---------- rendering of states ----------

  function renderStage(): void {
    video.hidden = mode !== 'live' && mode !== 'starting';
    img.hidden = mode !== 'photo';
    canvas.hidden = mode !== 'live' && mode !== 'photo';
    const state = (iconNode: Parameters<typeof icon>[0], title: string, text: string, ...actions: HTMLElement[]) =>
      fill(overlay, icon(iconNode, 32), h('h2', {}, title), h('p', {}, text), actions.length ? h('div', { class: 'state-actions' }, actions) : null);
    const uploadAgain = () => h('button', { class: 'btn', type: 'button', onclick: () => file.click() }, icon(ImageUp, 16), 'Unggah foto');
    overlay.hidden = false;
    switch (mode) {
      case 'idle':
        if (hasCamera === false) {
          state(CameraOff, 'Tidak ada kamera di perangkat ini', 'Unggah foto papan nama atau tulisan Latin. Aksaranya ditempel di atas foto, sama seperti di kamera ponsel.', uploadAgain());
        } else {
          state(ScanText, 'Kamera belum menyala', 'Tekan Mulai kamera, lalu arahkan ke tulisan Latin yang jelas: papan toko, nama jalan, atau tulisan tangan yang rapi.');
        }
        break;
      case 'starting':
        state(LoaderCircle, 'Menunggu izin kamera', 'Pilih Izinkan pada pertanyaan browser. Kamera hanya dipakai di halaman ini.');
        break;
      case 'denied':
        state(
          CameraOff,
          'Izin kamera ditolak',
          'Buka pengaturan situs di browser (ikon di samping alamat), ubah Kamera menjadi Izinkan, lalu tekan Coba lagi. Bisa juga dengan mengunggah foto.',
          h('button', { class: 'btn btn-primary', type: 'button', onclick: () => void start() }, icon(RefreshCw, 16), 'Coba lagi'),
          uploadAgain(),
        );
        break;
      case 'nocamera':
        state(CameraOff, 'Kamera tidak ditemukan', 'Perangkat ini tidak punya kamera yang bisa dipakai, atau kamera sedang dipakai aplikasi lain. Unggah foto sebagai gantinya.', uploadAgain());
        break;
      case 'insecure':
        state(CameraOff, 'Kamera butuh koneksi aman', 'Browser hanya mengizinkan kamera di alamat https atau localhost. Buka Nawala lewat https, atau unggah foto.', uploadAgain());
        break;
      case 'error':
        state(CircleAlert, 'Pembaca tulisan gagal dimuat', `Periksa koneksi untuk unduhan pertama (sekitar 8 MB, sesudahnya tersimpan untuk luring), lalu coba lagi. (${errorText})`, h('button', { class: 'btn btn-primary', type: 'button', onclick: () => location.reload() }, icon(RefreshCw, 16), 'Muat ulang'));
        break;
      default:
        overlay.hidden = true;
        fill(overlay, );
    }

    bar.hidden = !(mode === 'live' || mode === 'photo');
    const live = mode === 'live';
    const msg: Record<Hint, [Parameters<typeof icon>[0] | null, string]> = {
      none: [null, ''],
      loading: [LoaderCircle, progressLabel],
      reading: [ScanText, live ? 'Membaca tulisan…' : 'Membaca foto…'],
      dark: [SunDim, 'Terlalu gelap untuk dibaca. Cari tempat lebih terang atau nyalakan lampu.'],
      empty: [ScanText, live ? 'Belum ada tulisan terbaca. Dekatkan kamera dan tahan sebentar.' : 'Tidak ada tulisan Latin yang terbaca di foto ini. Coba foto yang lebih dekat dan tegak.'],
      found: [ScanText, `${fmt(lines.length)} baris terbaca. Ketuk satu baris untuk membukanya di Tulis.`],
    };
    const [ic, text] = msg[hint];
    fill(bar,
      ...(ic ? [icon(ic, 16)] : []),
      h('span', {}, text),
      hint === 'loading' ? h('span', { class: 'progress', 'aria-hidden': 'true' }, h('span', { style: `width:${Math.round(progress * 100)}%` })) : null,
    );

    fill(startBtn, ...(live ? [icon(CameraOff, 16), 'Hentikan kamera'] : [icon(Video, 16), 'Mulai kamera']));
    startBtn.disabled = hasCamera === false || mode === 'starting';
    startBtn.hidden = hasCamera === false;
  }

  function renderList(): void {
    const head = h(
      'div',
      { class: 'panel-head' },
      h('span', { class: 'eyebrow' }, 'Baris terbaca'),
      lines.length ? h('span', { class: 'mono muted' }, `${fmt(lines.length)} baris`) : null,
    );
    if (lines.length === 0) {
      const text =
        hint === 'dark'
          ? 'Gambar terlalu gelap. Begitu tulisan terbaca, setiap barisnya muncul di sini.'
          : hint === 'empty'
            ? 'Belum ada baris yang terbaca. Tulisan cetak yang tegak dan cukup besar paling mudah dibaca.'
            : 'Setiap baris Latin yang terbaca muncul di sini bersama aksaranya. Ketuk satu baris untuk membukanya di Tulis dan memilih bunyi e.';
      fill(listPanel,
        head,
        h('div', { class: 'panel-body' }, h('div', { class: 'state' }, icon(hint === 'dark' ? SunDim : Camera, 28), h('h2', {}, hint === 'loading' ? 'Menyiapkan pembaca tulisan' : 'Belum ada baris'), h('p', {}, text))),
      );
      return;
    }
    const { slice, footer, pages } = paginate(lines, page, (p) => {
      page = p;
      renderList();
    });
    const font = currentScript().font;
    fill(listPanel,
      head,
      h(
        'table',
        { class: 'table' },
        h(
          'tbody',
          {},
          slice.map((l) =>
            h(
              'tr',
              { class: 'line-row' },
              h(
                'td',
                {},
                h('span', { class: 'line-aksara', lang: currentScript().lang, style: `font-family:${font}` }, l.aksara?.text ?? ''),
                h(
                  'span',
                  { class: 'line-latin' },
                  l.text,
                  l.aksara?.confidence === 'perlu_cek' ? h('span', { class: 'status-cek line-cek' }, ' · perlu cek') : null,
                ),
              ),
              h('td', {}, h('button', { class: 'btn btn-quiet', type: 'button', onclick: () => open(l.text), 'aria-label': `Buka “${l.text}” di Tulis` }, 'Tulis', icon(ArrowUpRight, 16))),
            ),
          ),
        ),
      ),
      h('div', { class: 'fill' }),
      pages > 1 ? footer : null,
    );
  }

  function render(): void {
    renderStage();
    renderList();
    draw();
  }

  // ---------- OCR ----------

  async function ensureOcr(): Promise<boolean> {
    hint = 'loading';
    progress = 0;
    progressLabel = 'Memuat pembaca tulisan…';
    render();
    try {
      await loadOcr((stage, fraction) => {
        progress = fraction;
        progressLabel = stage === 'download' ? `Memuat data huruf Latin · ${fmt(Math.round(fraction * 100))}%` : 'Menyiapkan pembaca tulisan…';
        renderStage();
      });
      await document.fonts.load(`32px ${currentScript().font}`, '\uA9A4');
      return true;
    } catch (error) {
      stop();
      mode = 'error';
      errorText = error instanceof Error ? error.message : String(error);
      render();
      return false;
    }
  }

  /** Copies the image, scaled down, into a canvas for OCR. */
  function frame(sourceEl: HTMLVideoElement | HTMLImageElement, w: number, h: number): HTMLCanvasElement {
    const scale = Math.min(1, MAX_SIDE / Math.max(w, h));
    const c = document.createElement('canvas');
    c.width = Math.round(w * scale);
    c.height = Math.round(h * scale);
    c.getContext('2d', { willReadFrequently: true })?.drawImage(sourceEl, 0, 0, c.width, c.height);
    c.dataset.scale = String(scale);
    return c;
  }

  async function readImage(sourceEl: HTMLVideoElement | HTMLImageElement): Promise<void> {
    const c = frame(sourceEl, source.w, source.h);
    if (luminance(c) < DARK) {
      lines = [];
      hint = 'dark';
      return;
    }
    const scale = Number(c.dataset.scale);
    // Photos get a second pass; live frames keep to one so the overlay stays quick.
    const found = await recognize(c, mode === 'photo' ? 2 : 1);
    const script = currentScript().id;
    lines = await Promise.all(
      found.map(async (l) => ({
        ...l,
        box: { x: l.box.x / scale, y: l.box.y / scale, w: l.box.w / scale, h: l.box.h / scale },
        aksara: await transliterate(l.text, { script, spacing: 'keep', eChoices: [] }).catch(() => null),
      })),
    );
    page = 1;
    hint = lines.length ? 'found' : 'empty';
  }

  async function tick(): Promise<void> {
    if (mode !== 'live' || !video.videoWidth) return;
    const t0 = performance.now();
    source = { w: video.videoWidth, h: video.videoHeight };
    try {
      await readImage(video);
    } catch (error) {
      errorText = error instanceof Error ? error.message : String(error);
    }
    if (mode !== 'live') return;
    render();
    timer = window.setTimeout(() => void tick(), Math.max(0, FRAME_MS - (performance.now() - t0)));
  }

  // ---------- camera ----------

  function stop(): void {
    window.clearTimeout(timer);
    stream?.getTracks().forEach((t) => t.stop());
    stream = null;
    video.srcObject = null;
  }

  async function start(): Promise<void> {
    if (!window.isSecureContext || !navigator.mediaDevices?.getUserMedia) {
      mode = window.isSecureContext ? 'nocamera' : 'insecure';
      render();
      return;
    }
    clearPhoto();
    mode = 'starting';
    lines = [];
    render();
    try {
      stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: { ideal: 'environment' }, width: { ideal: 1920 }, height: { ideal: 1080 } },
        audio: false,
      });
    } catch (error) {
      const name = error instanceof DOMException ? error.name : '';
      mode = name === 'NotAllowedError' || name === 'SecurityError' ? 'denied' : 'nocamera';
      render();
      return;
    }
    video.srcObject = stream;
    await video.play().catch(() => undefined);
    mode = 'live';
    if (!(await ensureOcr())) return;
    if (mode !== 'live') return;
    hint = 'reading';
    render();
    void tick();
  }

  function clearPhoto(): void {
    if (photoUrl) URL.revokeObjectURL(photoUrl);
    photoUrl = null;
    img.removeAttribute('src');
  }

  file.addEventListener('change', async () => {
    const f = file.files?.[0];
    file.value = '';
    if (!f) return;
    stop();
    clearPhoto();
    photoUrl = URL.createObjectURL(f);
    img.src = photoUrl;
    try {
      await img.decode();
    } catch {
      mode = 'error';
      errorText = 'berkas ini bukan gambar yang bisa dibuka';
      render();
      return;
    }
    mode = 'photo';
    lines = [];
    source = { w: img.naturalWidth, h: img.naturalHeight };
    if (!(await ensureOcr())) return;
    hint = 'reading';
    render();
    try {
      await readImage(img);
    } catch (error) {
      mode = 'error';
      errorText = error instanceof Error ? error.message : String(error);
    }
    render();
  });

  startBtn.addEventListener('click', () => {
    if (mode === 'live' || mode === 'starting') {
      stop();
      mode = 'idle';
      hint = 'none';
      lines = [];
      render();
    } else {
      void start();
    }
  });

  document.addEventListener('visibilitychange', () => {
    if (document.hidden && mode === 'live') {
      stop();
      mode = 'idle';
      hint = 'none';
      render();
    }
  });

  onScriptChange(() => {
    if (mode === 'photo') void readImage(img).then(render);
  });

  render();

  return {
    el,
    enter: () => {
      if (hasCamera !== null) return;
      if (!navigator.mediaDevices?.enumerateDevices) {
        hasCamera = false;
        render();
        return;
      }
      navigator.mediaDevices
        .enumerateDevices()
        .then((devices) => {
          hasCamera = devices.some((d) => d.kind === 'videoinput');
          render();
        })
        .catch(() => {
          hasCamera = null;
        });
    },
    leave: () => {
      if (mode === 'live' || mode === 'starting') {
        stop();
        mode = 'idle';
        hint = 'none';
        render();
      }
    },
  };
}
