/** A household member as the expense forms need it. */
export interface Member {
    id: number;
    name: string;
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

/** Expenses grouped by month (`YYYY-MM`), keeping the server's order (newest first). */
export function byMonth(expenses: Expense[]): [string, Expense[]][] {
    const months = new Map<string, Expense[]>();
    for (const expense of expenses) {
        const month = expense.spent_on.slice(0, 7);
        months.set(month, [...(months.get(month) ?? []), expense]);
    }
    return [...months];
}

/** A transfer's receiver: its only participant. */
export function receiverOf(transfer: Expense): number {
    return transfer.participants[0]?.id ?? 0;
}
