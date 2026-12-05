import { useState } from 'react';

import { savePreferences } from './preferences';

/** Themes defined in resources/css/app.css; their names are translated (themes.*). */
export const themes = ['rosa', 'hell', 'dunkel'] as const;

export type Theme = (typeof themes)[number];

const STORAGE_KEY = 'huis-theme';

/** Theme colors for the browser UI (address/status bar), matching --bg per theme.
 *  Keep in sync with the inline script in resources/views/app.html. */
const browserColors: Record<Theme, string> = {
    rosa: '#f8cdea',
    hell: '#fafafa',
    dunkel: '#18181b',
};

/**
 * The theme of this browser. The inline script in resources/views/app.html applies the
 * stored theme before the first paint; this hook only reads and changes it. Changes are
 * also saved for the user, so other devices pick them up.
 */
export function useTheme(): [Theme, (theme: Theme, save?: boolean) => void] {
    const [theme, setTheme] = useState<Theme>(() => {
        const current = document.documentElement.dataset.theme;
        return themes.includes(current as Theme) ? (current as Theme) : 'rosa';
    });

    /** `save`: also store it for the user (off when the value comes from the server). */
    function change(next: Theme, save = true) {
        setTheme(next);
        document.documentElement.dataset.theme = next;
        document.querySelector('meta[name="theme-color"]')?.setAttribute('content', browserColors[next]);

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
