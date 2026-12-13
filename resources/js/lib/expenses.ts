import { useTranslation } from 'react-i18next';

/** A household member as the expense pages need it, former members included. */
export interface Member {
    id: number;
    /** Empty for a deleted account. */
    name: string;
    /** False for a former member: still named on old expenses, not offered for new ones. */
    active: boolean;
}

/** A member's name; "Former member" for a deleted account, and with `markFormer` "(former)" for one who left. */
export function useMemberName(): (member: Member | undefined, markFormer?: boolean) => string {
    const { t } = useTranslation();

    return (member, markFormer = false) => {
        if (!member) {
            return '?';
        }
        if (!member.name) {
            return t('members.deletedAccount');
        }
        return markFormer && !member.active ? t('members.former', { name: member.name }) : member.name;
    };
}

/** Today as `YYYY-MM-DD` in the browser's time zone (toISOString would be UTC). */
export function today(): string {
    const now = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** A `YYYY-MM-DD` day as a Date; noon avoids it shifting a day in time zones far from UTC. */
export function asDate(day: string): Date {
    return new Date(`${day}T12:00:00`);
}

export interface Expense {
    id: number;
    kind: 'expense' | 'transfer';
    title: string;
    /** In Rappen. */
    amount: number;
    /** `YYYY-MM-DD`. */
    spent_on: string;
    category: string | null;
    paid_by: number;
    created_by: number;
    /** Who changed it last; null until someone changes it. */
    updated_by: number | null;
    /** The recurring expense it was created from. */
    recurring_id: number | null;
    /** Who shares the expense, each with their part (in Rappen). A transfer's only participant is its receiver. */
    participants: { id: number; join: { amount: number } }[];
}

/** A suggested payment that settles the balances. */
export interface Settlement {
    from: number;
    to: number;
    /** In Rappen. */
    amount: number;
}

/** A transfer's receiver: its only participant. */
export function receiverOf(transfer: Expense): number {
    return transfer.participants[0]?.id ?? 0;
}
