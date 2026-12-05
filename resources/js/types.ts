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
}

export interface HouseholdLink {
    slug: string;
    name: string;
}
