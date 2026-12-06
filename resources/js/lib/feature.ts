/** Features with their own color (resources/css/app.css, `data-feature`). */
const colored = ['lists', 'notes', 'expenses'] as const;

export type ColoredFeature = (typeof colored)[number];

/** The feature of a URL like `/sunny-house/notes/…`, or null (login, profile, …). */
export function featureOf(url: string): ColoredFeature | null {
    const segment = url.split('?')[0].split('/')[2];
    return colored.includes(segment as ColoredFeature) ? (segment as ColoredFeature) : null;
}

/**
 * The browser UI (address/status bar) in the page's background color. Reads the computed
 * `--bg`, so it follows both theme and feature without a second color table.
 */
export function updateBrowserColor() {
    const background = getComputedStyle(document.documentElement).getPropertyValue('--bg').trim();
    if (background) {
        document.querySelector('meta[name="theme-color"]')?.setAttribute('content', background);
    }
}

/** Colors the page for the feature of `url` (pink when there is none). */
export function applyFeature(url: string) {
    const feature = featureOf(url);
    if (feature) {
        document.documentElement.dataset.feature = feature;
    } else {
        delete document.documentElement.dataset.feature;
    }
    updateBrowserColor();
}
