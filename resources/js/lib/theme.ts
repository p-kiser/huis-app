import { useState } from 'react';

/** Themes defined in resources/css/app.css. */
export const themes = [
    { id: 'rosa', label: 'Rosa' },
    { id: 'hell', label: 'Hell' },
    { id: 'dunkel', label: 'Dunkel' },
] as const;

export type Theme = (typeof themes)[number]['id'];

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
 * stored theme before the first paint; this hook only reads and changes it.
 */
export function useTheme(): [Theme, (theme: Theme) => void] {
    const [theme, setTheme] = useState<Theme>(() => {
        const current = document.documentElement.dataset.theme;
        return themes.some((t) => t.id === current) ? (current as Theme) : 'rosa';
    });

    function change(next: Theme) {
        setTheme(next);
        document.documentElement.dataset.theme = next;
        document.querySelector('meta[name="theme-color"]')?.setAttribute('content', browserColors[next]);

        try {
            localStorage.setItem(STORAGE_KEY, next);
        } catch {
            // Private mode: the theme still changes, it's just not remembered.
        }
    }

    return [theme, change];
}
