import { useEffect, useState } from 'react';

const formatter = new Intl.RelativeTimeFormat('de-CH', { numeric: 'auto' });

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

/** "gerade eben", "vor 5 Minuten", "gestern", "vor 3 Wochen" … */
export function relativeTime(timestamp: string, now: number): string {
    const seconds = (new Date(timestamp).getTime() - now) / 1000;

    for (const [unit, size] of units) {
        if (Math.abs(seconds) >= size) {
            return formatter.format(Math.round(seconds / size), unit);
        }
    }

    return 'gerade eben';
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
