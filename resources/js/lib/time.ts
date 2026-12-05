import { useEffect, useState } from 'react';

const formatters = new Map<string, Intl.RelativeTimeFormat>();

/** One formatter per locale, created on first use. */
function formatter(locale: string): Intl.RelativeTimeFormat {
    let format = formatters.get(locale);
    if (!format) {
        format = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
        formatters.set(locale, format);
    }
    return format;
}

const MINUTE = 60;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 365 * DAY],
    ['month', 30 * DAY],
    ['week', 7 * DAY],
    ['day', DAY],
    ['hour', HOUR],
    ['minute', MINUTE],
];

/**
 * "vor 5 Minuten", "gestern", "vor 3 Wochen" … in the given locale (Intl does the wording).
 * Under a minute returns `justNow`, already translated by the caller.
 */
export function relativeTime(timestamp: string, now: number, locale: string, justNow: string): string {
    const seconds = (new Date(timestamp).getTime() - now) / 1000;

    for (const [unit, size] of units) {
        if (Math.abs(seconds) >= size) {
            return formatter(locale).format(Math.round(seconds / size), unit);
        }
    }

    return justNow;
}

/** The current time, refreshed every minute so relative times stay correct while the page is open. */
export function useNow(intervalMs = 60_000): number {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const id = setInterval(() => setNow(Date.now()), intervalMs);
        return () => clearInterval(id);
    }, [intervalMs]);

    return now;
}
