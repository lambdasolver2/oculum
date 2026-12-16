// Browser-only storage bridge. Rune owns every view and interaction.
const prefix = 'oculum-static-' + self.registration.scope + '-';
const cacheName = prefix + '__BUILD_ID__';
const root = new URL(self.registration.scope);
self.addEventListener('install', event => {
  event.waitUntil(self.skipWaiting());
});
self.addEventListener('activate', event => {
  event.waitUntil((async () => {
    for (const key of await caches.keys()) {
      if (key.startsWith(prefix) && key !== cacheName) await caches.delete(key);
    }
    await self.clients.claim();
  })());
});
self.addEventListener('fetch', event => {
  const request = event.request;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== root.origin ||
      !url.pathname.startsWith(root.pathname) || request.headers.has('Range')) return;
  const path = url.pathname.slice(root.pathname.length);
  const mesh = /^anatomy\/(?:detail\/)?\w+\.mesh$/.test(path);
  if (!mesh && !/^(?:index\.html|app\.js|app_bg\.wasm|Inter-[\w-]+\.ttf|snippets\/.*\.js)?$/.test(path)) return;
  event.respondWith((async () => {
    const store = await caches.open(cacheName).catch(() => null);
    if (!store) return fetch(request);
    const key = new URL(path, root).href;
    const saved = await store.match(key);
    if (mesh && saved && url.searchParams.get('attempt') === '0') return saved;
    try {
      const response = await fetch(request);
      if (response.status === 200) {
        event.waitUntil(store.put(key, response.clone()).catch(() => {}));
      }
      return response;
    } catch (error) {
      if (saved) return saved;
      throw error;
    }
  })());
});
