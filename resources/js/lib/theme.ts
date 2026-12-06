import { useState } from 'react';

import { updateBrowserColor } from './feature';
import { savePreferences } from './preferences';

/** Themes defined in resources/css/app.css; their names are translated (themes.*). */
export const themes = ['hell', 'fancy', 'dunkel'] as const;

export type Theme = (typeof themes)[number];

const STORAGE_KEY = 'huis-theme';

/**
 * The theme of this browser. The inline script in resources/views/app.html applies the
 * stored theme before the first paint; this hook only reads and changes it. Changes are
 * also saved for the user, so other devices pick them up.
 */
export function useTheme(): [Theme, (theme: Theme, save?: boolean) => void] {
    const [theme, setTheme] = useState<Theme>(() => {
        const current = document.documentElement.dataset.theme;
        return themes.includes(current as Theme) ? (current as Theme) : 'hell';
    });

    /** `save`: also store it for the user (off when the value comes from the server). */
    function change(next: Theme, save = true) {
        setTheme(next);
        document.documentElement.dataset.theme = next;
        updateBrowserColor();

        try {
            localStorage.setItem(STORAGE_KEY, next);
        } catch {
            // Private mode: the theme still changes, it's just not remembered.
        }

        if (save) {
            savePreferences({ theme: next });
        }
    }

    return [theme, change];
}
