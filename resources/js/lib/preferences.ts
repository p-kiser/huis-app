import { router } from '@inertiajs/react';

/**
 * Saves theme and/or language for the logged-in user, so they follow them to every
 * device. Best effort: offline it fails quietly and the choice stays in this browser.
 */
export function savePreferences(preferences: { theme?: string; locale?: string }) {
    router.put('/profile/preferences', preferences, { preserveState: true, preserveScroll: true });
}
