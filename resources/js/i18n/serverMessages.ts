import { useTranslation } from 'react-i18next';

/**
 * Messages the server sends that we can't turn into keys there, because the framework
 * writes them itself. Mapped to our keys; everything else from the server already is a key.
 */
const frameworkMessages: Record<string, string> = {
    'These credentials do not match our records.': 'errors.login.credentials',
};

/**
 * Translates a message from the server (validation error, error page): a known key is
 * translated, a known framework message mapped, anything else shown as it is.
 */
export function useServerMessage(): (message: string | undefined) => string | undefined {
    const { t, i18n } = useTranslation();

    return (message) => {
        if (!message) {
            return undefined;
        }

        const key = frameworkMessages[message] ?? message;
        // Dynamic keys from the server can't be checked at compile time, hence the cast.
        return i18n.exists(key) ? t(key as never) : message;
    };
}
