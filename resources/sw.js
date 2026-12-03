"use strict";

// Served at /sw.js by laravel-rust-pwa. The cache version changes with the package version, the
// manifest, the precached URLs and PWA_CACHE_VERSION, so the browser installs this worker again
// and the new worker drops the old caches when it takes over.
const CACHE_PREFIX = "erag-pwa-";
const CACHE_VERSION = "__CACHE_VERSION__";
const PRECACHE = `${CACHE_PREFIX}precache-${CACHE_VERSION}`;
const RUNTIME = `${CACHE_PREFIX}runtime-${CACHE_VERSION}`;
const OFFLINE_URL = "__OFFLINE_URL__";
const PRECACHE_URLS = __PRECACHE_URLS__;
const STATIC_DESTINATIONS = ["style", "script", "image", "font", "manifest"];
const RUNTIME_LIMIT = 200;

// Precache the offline page, the manifest, the icons and the configured core assets, bypassing
// the HTTP cache. A new version then waits until the page asks it to take over.
self.addEventListener("install", (event) => {
    event.waitUntil(
        caches.open(PRECACHE).then((cache) =>
            cache.addAll(PRECACHE_URLS.map((url) => new Request(url, { cache: "reload" })))
        )
    );
});

// Sent by the page when the user accepts the update.
self.addEventListener("message", (event) => {
    if (event.data && event.data.type === "SKIP_WAITING") {
        self.skipWaiting();
    }
});

// Drop this package's caches from earlier versions, turn on navigation preload, then control the
// open pages.
self.addEventListener("activate", (event) => {
    event.waitUntil((async () => {
        const keys = await caches.keys();
        await Promise.all(
            keys
                .filter((key) => key.startsWith(CACHE_PREFIX) && key !== PRECACHE && key !== RUNTIME)
                .map((key) => caches.delete(key))
        );

        if (self.registration.navigationPreload) {
            await self.registration.navigationPreload.enable();
        }

        await self.clients.claim();
    })());
});

self.addEventListener("fetch", (event) => {
    const request = event.request;
    const url = new URL(request.url);

    if (request.method !== "GET" || url.origin !== self.location.origin) {
        return;
    }

    if (request.mode === "navigate") {
        event.respondWith(page(event, url));
        return;
    }

    if (STATIC_DESTINATIONS.includes(request.destination) || PRECACHE_URLS.includes(url.pathname)) {
        event.respondWith(asset(event));
    }
});

// Pages: the network first, so users see fresh content. When the network fails, the cached copy
// of a precached page, otherwise the offline page. Only precached pages are stored, so private
// pages never stay on the device.
async function page(event, url) {
    const precached = PRECACHE_URLS.includes(url.pathname + url.search);

    try {
        const response = (await event.preloadResponse) || (await fetch(event.request));

        if (precached && response.ok && !response.redirected) {
            const copy = response.clone();
            event.waitUntil(caches.open(PRECACHE).then((cache) => cache.put(event.request, copy)));
        }

        return response;
    } catch (error) {
        const cached = precached ? await caches.match(event.request) : undefined;

        return cached || (await caches.match(OFFLINE_URL)) || Response.error();
    }
}

// Static assets: the cache first, then the network, keeping a copy of each successful response.
// Offline, an asset that isn't cached fails as it would without the service worker.
async function asset(event) {
    const cached = await caches.match(event.request);
    if (cached) {
        return cached;
    }

    let response;
    try {
        response = await fetch(event.request);
    } catch {
        return Response.error();
    }
    if (response.ok && response.type === "basic") {
        const copy = response.clone();
        event.waitUntil(
            caches.open(RUNTIME).then((cache) => cache.put(event.request, copy).then(() => trim(cache)))
        );
    }

    return response;
}

// Keep the runtime cache to its newest RUNTIME_LIMIT entries.
async function trim(cache) {
    const keys = await cache.keys();
    const old = keys.slice(0, Math.max(0, keys.length - RUNTIME_LIMIT));

    await Promise.all(old.map((key) => cache.delete(key)));
}
