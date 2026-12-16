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
  // The Rune offline panel requests one asset per step. Only the worker
  // knows the active cache version. A successful response means the body
  // has been fully stored, rather than just receiving its HTTP headers.
  if (request.method === 'GET' && url.origin === root.origin &&
      url.pathname === root.pathname + 'offline-step') {
    event.respondWith((async () => {
      const path = url.searchParams.get('asset') || '';
      if (!/^(?:\.\/|index\.html|app\.js|(?:app_bg|spell)\.wasm|Inter-[\w-]+\.ttf|snippets\/[\w/-]+\.js|anatomy\/(?:(?:detail|extras)\/)?[\w-]+\.mesh)$/.test(path))
        return new Response(null, {status:400});
      const key = new URL(path,root).href;
      const cache = await caches.open(cacheName);
      if (!(await cache.match(key))) await cache.add(key);
      return new Response(null,{status:204, headers:{'Cache-Control':'no-store'}});
    })().catch(() => new Response(null, {status:503})));
    return;
  }
  if (request.method !== 'GET' || url.origin !== root.origin ||
      !url.pathname.startsWith(root.pathname) || request.headers.has('Range')) return;
  const path = url.pathname.slice(root.pathname.length);
  const mesh = /^anatomy\/(?:(?:detail|extras)\/)?[\w-]+\.mesh$/.test(path);
  if (!mesh && !/^(?:index\.html|app\.js|(?:app_bg|spell)\.wasm|Inter-[\w-]+\.ttf|snippets\/.*\.js)?$/.test(path)) return;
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
