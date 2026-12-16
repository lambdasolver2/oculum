// Browser-only storage bridge. Rune owns every view and interaction.
const prefix = 'oculum-static-' + self.registration.scope + '-';
const cacheName = prefix + '__BUILD_ID__';
const root = new URL(self.registration.scope);
const anatomy = /^anatomy\/(?:(?:(?:detail|extras)\/)?[\w-]+\.mesh|archive\/[\w-]+\.idx|radiograph\/[\w-]+\.gray|volumes\/[\w-]+\.(?:ctz|bin)|(?:scans|exams)\/[\w-]+\.bin|sections\/\d+\.rgb|mr-(?:male|female)\.bin|voxels\/[\w-]+\.vox)$/;
const shell = /^(?:\.\/|index\.html|(?:app|render|vision)\.js|(?:app_bg|spell)\.wasm|Inter-[\w-]+\.ttf|snippets\/[\w/-]+\.js)$/;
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
      if (!shell.test(path) && !anatomy.test(path))
        return new Response(null, {status:400});
      const key = new URL(path,root).href;
      const cache = await caches.open(cacheName);
      if (!(await cache.match(key))) {
        for(let attempt=0;attempt<3;attempt++){
          try {
            const response=await fetch(key,{priority:'low',cache:attempt?'reload':'default'});
            if (!response.ok) return new Response(null,{status:response.status});
            await cache.put(key,response);
            break;
          } catch(error) {
            if(error.name==='QuotaExceededError') return new Response(null,{status:507});
            if(attempt===2) throw error;
          }
        }
      }
      return new Response(null,{status:204, headers:{'Cache-Control':'no-store'}});
    })().catch(() => new Response(null, {status:503})));
    return;
  }
  if (request.method !== 'GET' || url.origin !== root.origin ||
      !url.pathname.startsWith(root.pathname) || request.headers.has('Range')) return;
  const path = url.pathname.slice(root.pathname.length);
  const asset = anatomy.test(path);
  if (!asset && path && !shell.test(path)) return;
  event.respondWith((async () => {
    const store = await caches.open(cacheName).catch(() => null);
    if (!store) return fetch(request);
    const key = new URL(path, root).href;
    const saved = await store.match(key);
    if (asset && saved && !Number(url.searchParams.get('attempt'))) return saved;
    // Workers import the same glue as the page. Reuse this build's cached
    // modules and verify small responses before passing them to Chrome:
    // a forwarded preview can close a stream after returning 200 headers.
    const module = path.endsWith('.js') || path.endsWith('.ttf');
    // Looking up the client during a module worker's bootstrap can wait for
    // that same worker to finish loading. Use the import's referrer instead.
    if (module && saved && !url.search &&
        (path.startsWith('snippets/') || /\/(?:render|vision)\.js$/.test(request.referrer))) return saved;
    for (let attempt = 0; ; attempt++) {
      try {
        const response = await fetch(request, attempt ? {cache: 'reload'} : {});
        if (response.status === 200) {
          if (module) await response.clone().arrayBuffer();
          event.waitUntil(store.put(key, response.clone()).catch(() => {}));
        }
        return response;
      } catch (error) {
        if (saved) return saved;
        if (!module || attempt >= 2) throw error;
      }
    }
  })());
});
