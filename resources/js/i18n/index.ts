import i18n from 'i18next';
import { useState } from 'react';
import { initReactI18next, useTranslation } from 'react-i18next';

import { savePreferences } from '../lib/preferences';

import apc from './locales/apc.json';
import deCH from './locales/de-CH.json';
import enUS from './locales/en-US.json';
import sqXK from './locales/sq-XK.json';

/**
 * Supported languages. `code` is the i18next language and the stored choice, `intl` the
 * locale for dates and numbers, `dir` the text direction (Arabic will need "rtl").
 */
export const languages = [
    { code: 'de-CH', label: 'Deutsch', intl: 'de-CH', dir: 'ltr' },
    { code: 'en-US', label: 'English', intl: 'en-US', dir: 'ltr' },
    { code: 'sq-XK', label: 'Shqip', intl: 'sq-XK', dir: 'ltr' },
    // Levantine Arabic. Browsers have no Intl data for `apc`, so dates and numbers use Arabic.
    { code: 'apc', label: 'عربي شامي', intl: 'ar', dir: 'rtl' },
] as const;

export type Language = (typeof languages)[number]['code'];

const STORAGE_KEY = 'huis-language';
const FALLBACK: Language = 'de-CH';

/** Every key of de-CH is checked at compile time: t('notes.nwe') doesn't compile. */
declare module 'i18next' {
    interface CustomTypeOptions {
        resources: { translation: typeof deCH };
    }
}

/** The stored choice, else the first browser language we support (by language, e.g. "de-DE" -> de-CH). */
function detect(): Language {
    try {
        const stored = localStorage.getItem(STORAGE_KEY);
        if (languages.some((l) => l.code === stored)) {
            return stored as Language;
        }
    } catch {
        // No storage (private mode): fall through to the browser languages.
    }

    for (const wanted of navigator.languages ?? [navigator.language]) {
        const prefix = wanted.split('-')[0];
        const match =
            languages.find((l) => l.code === wanted) ??
            // By language only: de-DE -> de-CH, sq -> sq-XK, ar-LB -> apc (via its Intl locale "ar").
            languages.find((l) => l.code.split('-')[0] === prefix || l.intl.split('-')[0] === prefix);
        if (match) {
            return match.code;
        }
    }

    return FALLBACK;
}

function applyToDocument(code: Language) {
    const language = languages.find((l) => l.code === code) ?? languages[0];
    // For screen readers, hyphenation and spell checking.
    document.documentElement.lang = code;
    document.documentElement.dir = language.dir;
}

const initial = detect();
applyToDocument(initial);

void i18n.use(initReactI18next).init({
    // `satisfies` makes every language provide exactly the keys of de-CH: a missing or
    // misspelled key in another language fails the type check.
    resources: {
        'de-CH': { translation: deCH },
        'en-US': { translation: enUS satisfies typeof deCH },
        'sq-XK': { translation: sqXK satisfies typeof deCH },
        apc: { translation: apc satisfies typeof deCH },
    },
    lng: initial,
    // A missing key falls back to German instead of showing "notes.new".
    fallbackLng: FALLBACK,
    // React escapes already.
    interpolation: { escapeValue: false },
});

/** The locale for Intl (dates, numbers) of the current language. */
export function intlLocale(code: string = i18n.language): string {
    return languages.find((l) => l.code === code)?.intl ?? 'de-CH';
}

/**
 * Current language and a setter that switches, updates <html lang/dir>, remembers it in
 * this browser and saves it for the user (`save`, off when the value comes from the server).
 */
export function useLanguage(): [Language, (code: Language, save?: boolean) => void] {
    const { i18n: instance } = useTranslation();
    const [language, setLanguage] = useState<Language>(instance.language as Language);

    function change(code: Language, save = true) {
        setLanguage(code);
        void instance.changeLanguage(code);
        applyToDocument(code);

        try {
            localStorage.setItem(STORAGE_KEY, code);
        } catch {
            // Not remembered, but still switched.
        }

        if (save) {
            savePreferences({ locale: code });
        }
    }

    return [language, change];
}

export default i18n;
