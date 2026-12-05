const formatters = new Map<string, Intl.NumberFormat>();

/** One formatter per locale, created on first use. */
function formatter(locale: string): Intl.NumberFormat {
    let format = formatters.get(locale);
    if (!format) {
        format = new Intl.NumberFormat(locale, { style: 'currency', currency: 'CHF' });
        formatters.set(locale, format);
    }
    return format;
}

/**
 * An amount in Rappen as the locale writes CHF: "CHF 1’234.50" in de-CH.
 * Amounts are integers everywhere else; only the display divides.
 */
export function formatChf(rappen: number, locale: string): string {
    return formatter(locale).format(rappen / 100);
}

/** Rappen as an input value people can edit again: 1250 -> "12.50". */
export function rappenToInput(rappen: number): string {
    return (rappen / 100).toFixed(2);
}
