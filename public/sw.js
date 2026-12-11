// Service worker: keeps the shopping lists readable without a network connection.
//
// - Built assets (/build/assets/*) never change (hashed names): cache first.
// - List and note pages (/{household}/lists*, /{household}/notes): network first with a short timeout, fall back to the last cached copy.
//   Inertia requests the same URL as HTML (first load) and as JSON (X-Inertia header, client-side
//   navigation), so both are cached separately.
// - Start page (/): network first; offline, redirect to a cached list page.
// - Everything else (POST/DELETE, other routes, other origins) goes straight to the network.
//
// Cached pages hold personal data and aren't kept per user. So they go whenever the server shows
// the login page: after logout (the app also clears them then), an expired session, or a logout
// by a password change on another device. Otherwise the next person on a shared device would see
// them offline.

const VERSION = 'v2'; // bump to drop old caches (v1 cached the old /items URLs)
const ASSETS = `assets-${VERSION}`;
const PAGES_HTML = `pages-html-${VERSION}`;
const PAGES_INERTIA = `pages-inertia-${VERSION}`;
const NETWORK_TIMEOUT_MS = 4000;
// Pages readable offline: /{household}/lists, /{household}/lists/me, /{household}/notes
const LIST_PAGE = /^\/[a-z0-9-]+\/(lists(\/me)?|notes)$/;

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
    } else if (LIST_PAGE.test(url.pathname)) {
        const cacheName = request.headers.has('X-Inertia') ? PAGES_INERTIA : PAGES_HTML;
        event.respondWith(networkFirst(request, cacheName));
    } else if (url.pathname === '/' && request.mode === 'navigate') {
        event.respondWith(startPage(request));
    } else if (url.pathname === '/login') {
        event.respondWith(watchForLogin(fetch(request)));
    }
});

/** Clears the cached pages if `response` is the login page, i.e. nobody is logged in. */
async function watchForLogin(pending) {
    const response = await pending;
    if (response.ok && new URL(response.url).pathname === '/login') {
        await clearPages();
    }
    return response;
}

async function clearPages() {
    await Promise.all([caches.delete(PAGES_HTML), caches.delete(PAGES_INERTIA)]);
}

/**
 * The installed app starts at "/", which the server redirects to the household's list.
 * Redirects aren't cached, so offline we redirect to a cached list page ourselves.
 */
async function startPage(request) {
    try {
        return await watchForLogin(fetchWithTimeout(request, NETWORK_TIMEOUT_MS));
    } catch {
        const cache = await caches.open(PAGES_HTML);
        const keys = await cache.keys();
        const list = keys.find((key) => LIST_PAGE.test(new URL(key.url).pathname));
        return list ? Response.redirect(list.url, 302) : Response.error();
    }
}

/** Cache every built asset listed in Vite's manifest. List pages are cached on the first visit. */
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
        const response = await watchForLogin(fetchWithTimeout(request, NETWORK_TIMEOUT_MS));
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
