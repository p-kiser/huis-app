import { useEffect, useState } from 'react';

/**
 * Whether the browser thinks it has a network connection.
 * `false` is reliable (no network at all); `true` only means "some network", not that the server is reachable.
 */
export function useOnline(): boolean {
    const [online, setOnline] = useState(() => navigator.onLine);

    useEffect(() => {
        const goOnline = () => setOnline(true);
        const goOffline = () => setOnline(false);

        window.addEventListener('online', goOnline);
        window.addEventListener('offline', goOffline);

        return () => {
            window.removeEventListener('online', goOnline);
            window.removeEventListener('offline', goOffline);
        };
    }, []);

    return online;
}

/** Removes the cached list pages (see public/sw.js), so no personal data stays on the device after logout. */
export async function clearPageCaches(): Promise<void> {
    if (!('caches' in window)) {
        return;
    }

    const keys = await caches.keys();
    await Promise.all(keys.filter((key) => key.startsWith('pages-')).map((key) => caches.delete(key)));
}
