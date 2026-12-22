// Offline cache for the Nawala playground. Built by vite.config.ts.
const VERSION = '__VERSION__';
const SHELL = `nawala-shell-${VERSION}`;
const OCR = 'nawala-ocr-v1';
const PRECACHE = __PRECACHE__;

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(SHELL)
      .then((cache) => cache.addAll(PRECACHE))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== SHELL && k !== OCR).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;

  // Pages: network first so a new build shows up, cache when offline.
  if (request.mode === 'navigate') {
    event.respondWith(
      fetch(request)
        .then((response) => {
          const copy = response.clone();
          caches.open(SHELL).then((cache) => cache.put('./', copy));
          return response;
        })
        .catch(() => caches.match('./', { ignoreSearch: true })),
    );
    return;
  }

  // OCR engine and language data: kept after the first camera use.
  const isOcr = url.pathname.includes('/vendor/tessdata/') || url.pathname.includes('/vendor/tesseract-core/');
  event.respondWith(
    caches.match(request, { ignoreSearch: true }).then(
      (hit) =>
        hit ||
        fetch(request).then((response) => {
          if (isOcr && response.ok) {
            const copy = response.clone();
            caches.open(OCR).then((cache) => cache.put(request, copy));
          }
          return response;
        }),
    ),
  );
});
