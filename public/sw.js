// Service worker: keeps the shopping lists readable without a network connection.
//
// - Built assets (/build/assets/*) never change (hashed names): cache first.
// - List pages (/items*): network first with a short timeout, fall back to the last cached copy.
//   Inertia requests the same URL as HTML (first load) and as JSON (X-Inertia header, client-side
//   navigation), so both are cached separately.
// - Everything else (POST/DELETE, other routes, other origins) goes straight to the network.

const VERSION = 'v1';
const ASSETS = `assets-${VERSION}`;
const PAGES_HTML = `pages-html-${VERSION}`;
const PAGES_INERTIA = `pages-inertia-${VERSION}`;
const NETWORK_TIMEOUT_MS = 4000;

self.addEventListener('install', (event) => {
    event.waitUntil(precache());
    self.skipWaiting();
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        (async () => {
            const current = [ASSETS, PAGES_HTML, PAGES_INERTIA];
            const keys = await caches.keys();
            await Promise.all(keys.filter((key) => !current.includes(key)).map((key) => caches.delete(key)));
            await self.clients.claim();
        })(),
    );
});

self.addEventListener('fetch', (event) => {
    const { request } = event;
    const url = new URL(request.url);

    if (request.method !== 'GET' || url.origin !== self.location.origin) {
        return;
    }

    if (url.pathname.startsWith('/build/assets/')) {
        event.respondWith(cacheFirst(request));
    } else if (url.pathname === '/items' || url.pathname.startsWith('/items/')) {
        const cacheName = request.headers.has('X-Inertia') ? PAGES_INERTIA : PAGES_HTML;
        event.respondWith(networkFirst(request, cacheName));
    }
});

/** Cache every built asset listed in Vite's manifest, plus the lists if the user is logged in. */
async function precache() {
    try {
        const response = await fetch('/build/manifest.json', { cache: 'no-store' });
        if (response.ok) {
            const manifest = await response.json();
            const files = new Set();
            for (const chunk of Object.values(manifest)) {
                files.add(`/build/${chunk.file}`);
                for (const css of chunk.css ?? []) {
                    files.add(`/build/${css}`);
                }
            }
            const cache = await caches.open(ASSETS);
            await cache.addAll([...files]);
        }
    } catch {
        // No production build (e.g. Vite dev server): assets are cached on first use instead.
    }

    const pages = await caches.open(PAGES_HTML);
    for (const path of ['/items', '/items/personal']) {
        try {
            const response = await fetch(path);
            if (isCacheable(response)) {
                await pages.put(path, response);
            }
        } catch {
            // Offline or not logged in: cached on the next visit instead.
        }
    }
}

async function cacheFirst(request) {
    const cache = await caches.open(ASSETS);
    const cached = await cache.match(request);
    if (cached) {
        return cached;
    }

    const response = await fetch(request);
    if (response.ok) {
        await cache.put(request, response.clone());
    }
    return response;
}

async function networkFirst(request, cacheName) {
    const cache = await caches.open(cacheName);

    try {
        const response = await fetchWithTimeout(request, NETWORK_TIMEOUT_MS);
        if (isCacheable(response)) {
            await cache.put(request, response.clone());
        }
        return response;
    } catch {
        const cached = await cache.match(request, { ignoreVary: true });
        return cached ?? Response.error();
    }
}

/** Only successful, non-redirected answers: never cache the login redirect or an error page. */
function isCacheable(response) {
    return response.ok && !response.redirected;
}

function fetchWithTimeout(request, ms) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), ms);
    return fetch(request, { signal: controller.signal }).finally(() => clearTimeout(timer));
}
