import type { Language } from './i18n';
import type { Theme } from './lib/theme';

/** Props every page receives from HandleInertiaRequests::share. */
export interface SharedProps {
    name: string;
    status: string | null;
    user: CurrentUser | null;
    households: HouseholdLink[];
    /** The household in the URL; null outside of household pages. */
    household: HouseholdLink | null;
    [key: string]: unknown;
}

export interface CurrentUser {
    id: number;
    name: string;
    email: string;
    /** Saved choices; null until the user picks one (the browser's own choice applies). */
    theme: Theme | null;
    locale: Language | null;
}

export interface HouseholdLink {
    slug: string;
    name: string;
}
