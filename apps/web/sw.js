// The build supplies hashes of the actual files served under this Pages scope.
const files = __FILE_HASHES__;
const root = new URL(self.registration.scope);
const cacheName = `oculum-files-${root.href}`;
const legacyPrefix = `oculum-static-${root.href}-`;
const pending = new Map();
const known = path => Object.hasOwn(files, path);
function key(path) {
  const url = new URL(path, root);
  url.searchParams.set('sha256', files[path]);
  return url.href;
}

// Bring forward downloads from the old build-wide cache once. Check each
// file separately and migrate sequentially to bound peak memory.
async function maintain() {
  const store = await caches.open(cacheName);
  const current = new Set(Object.keys(files).map(key));
  for (const request of await store.keys()) {
    if (!current.has(request.url)) await store.delete(request);
  }
  for (const name of await caches.keys()) {
    if (!name.startsWith(legacyPrefix)) continue;
    const old = await caches.open(name);
    for (const request of await old.keys()) {
      const path = new URL(request.url).pathname.slice(root.pathname.length) || 'index.html';
      if (!known(path) || await store.match(key(path))) continue;
      const response = await old.match(request);
      if (!response) continue;
      const hash = await crypto.subtle.digest('SHA-256', await response.clone().arrayBuffer());
      if (btoa(String.fromCharCode(...new Uint8Array(hash))) === files[path]) {
        await store.put(key(path), response);
      }
    }
    await caches.delete(name);
  }
}

self.addEventListener('install', event => event.waitUntil(self.skipWaiting()));
self.addEventListener('activate', event => {
  event.waitUntil((async () => {
    try { await maintain(); } catch (e) { console.warn('Atlas cache maintenance:', e); }
    await self.clients.claim();
  })());
});

async function download(store, path, background, keep) {
  const url = new URL(path, root);
  for (let attempt = 0; ; attempt++) {
    try {
      // Check the decoded response against the manifest before caching it.
      // This also rejects truncated transfers and mixed deployment versions.
      const response = await fetch(url, {
        integrity: `sha256-${files[path]}`,
        priority: background ? 'low' : 'auto',
        cache: 'reload',
      });
      if (response.status !== 200) throw new Error(`HTTP ${response.status}`);
      const save = store.put(key(path), response.clone());
      if (background) {
        try {
          await save;
        } catch (error) {
          throw error;
        }
        return response;
      }
      // Hand the foreground response to the page at once; the cache copy
      // finishes in parallel, kept alive by the fetch event's waitUntil.
      keep(save.catch(() => {
        // A full cache must not prevent a foreground view from opening.
      }));
      return response;
    } catch (error) {
      if (error.name === 'QuotaExceededError' || attempt >= 2) throw error;
    }
  }
}

async function load(path, background, retry, keep = () => {}) {
  const store = await caches.open(cacheName);
  const saved = await store.match(key(path), {ignoreVary:true});
  if (saved && !retry) return saved;
  // A click can request the same file as the background preloader, but it
  // must not queue behind a low-priority transfer or a retry.
  let entry = pending.get(path);
  if (!entry || retry || (entry.background && !background)) {
    const next = { background, promise: null };
    next.promise = download(store, path, background, keep);
    pending.set(path, next);
    next.promise.then(() => {}, () => {}).finally(() => {
      if (pending.get(path) === next) pending.delete(path);
    });
    entry = next;
  }
  return (await entry.promise).clone();
}

self.addEventListener('fetch', event => {
  const request = event.request;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== root.origin ||
      !url.pathname.startsWith(root.pathname) || request.headers.has('Range')) return;
  const path = url.pathname.slice(root.pathname.length) || 'index.html';
  if (path === 'offline-step') {
    const asset = url.searchParams.get('asset');
    if (!known(asset)) {
      event.respondWith(new Response(null, {status:400}));
      return;
    }
    event.respondWith(load(asset, true, false)
      .then(() => new Response(null, {status:204, headers:{'Cache-Control':'no-store'}}))
      .catch(e => new Response(null, {status:e.name === 'QuotaExceededError' ? 507 : 503})));
    return;
  }
  // version.json and the worker update check always go to the server.
  if (!known(path)) return;
  const retry = request.cache === 'no-store' || Number(url.searchParams.get('attempt')) > 0 ||
    Number(url.searchParams.get('r')) > 0;
  const waits = [];
  let release;
  const keepAlive = new Promise(resolve => { release = resolve; });
  event.waitUntil(keepAlive);
  const response = load(path, false, retry, save => waits.push(Promise.resolve(save)))
    .catch(() => fetch(request));
  event.respondWith(response);
  Promise.resolve(response).then(
    () => Promise.allSettled(waits).then(release),
    () => release()
  );
});
