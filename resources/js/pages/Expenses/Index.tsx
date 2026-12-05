import { Form, usePage } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { intlLocale } from '../../i18n';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { categoryIcon, groupCategories } from '../../lib/categories';
import { formatChf } from '../../lib/money';
import { useOnline } from '../../lib/offline';
import type { HouseholdLink, SharedProps } from '../../types';

interface Expense {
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
}

interface Member {
    id: number;
    name: string;
}

interface Props extends SharedProps {
    expenses: Expense[];
    members: Member[];
    /** Category keys (`group.category`) in display order. */
    categories: string[];
}

/** Today as `YYYY-MM-DD` in the browser's time zone (toISOString would be UTC). */
function today(): string {
    const now = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** Expenses grouped by month (`YYYY-MM`), keeping the server's order (newest first). */
function byMonth(expenses: Expense[]): [string, Expense[]][] {
    const months = new Map<string, Expense[]>();
    for (const expense of expenses) {
        const month = expense.spent_on.slice(0, 7);
        months.set(month, [...(months.get(month) ?? []), expense]);
    }
    return [...months];
}

export default function Index() {
    const { expenses, members, categories, household } = usePage<Props>().props;
    const [adding, setAdding] = useState(false);
    const online = useOnline();
    const { t } = useTranslation();
    const locale = intlLocale();

    if (!household) {
        return null;
    }

    const nameOf = (id: number) => members.find((member) => member.id === id)?.name ?? '?';
    const monthFormat = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' });
    const dayFormat = new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short' });
    // Noon avoids the date shifting a day in time zones far from UTC.
    const asDate = (day: string) => new Date(`${day}T12:00:00`);

    return (
        <div className="flex flex-col gap-4 p-4">
            <div className="flex items-center justify-between">
                <h1 className="font-fancy text-xl font-semibold">{t('expenses.title')}</h1>
                <button
                    type="button"
                    onClick={() => setAdding(true)}
                    disabled={!online}
                    className="flex items-center gap-1 rounded bg-accent px-3 py-2 text-sm font-medium text-accent-fg disabled:opacity-50"
                >
                    <Plus className="size-4" aria-hidden />
                    {t('expenses.new')}
                </button>
            </div>

            {expenses.length === 0 && <p className="text-muted">{t('expenses.empty')}</p>}

            {byMonth(expenses).map(([month, items]) => {
                // Transfers move money between members; they aren't spending.
                const total = items
                    .filter((expense) => expense.kind === 'expense')
                    .reduce((sum, expense) => sum + expense.amount, 0);

                return (
                    <section key={month} className="flex flex-col gap-1">
                        <h2 className="flex justify-between px-1 text-sm text-muted">
                            <span>{monthFormat.format(asDate(`${month}-01`))}</span>
                            <span className="tabular-nums">{formatChf(total, locale)}</span>
                        </h2>
                        <ul className="flex flex-col divide-y divide-border rounded-lg bg-surface">
                            {items.map((expense) => {
                                const Icon = categoryIcon(expense.category);

                                return (
                                    <li key={expense.id} className="flex items-center gap-3 px-3 py-2">
                                        <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-feature-expenses text-zinc-900">
                                            <Icon className="size-5" aria-hidden />
                                        </span>
                                        <div className="min-w-0 flex-1">
                                            <p className="truncate" dir="auto">
                                                {expense.title}
                                            </p>
                                            <p className="text-sm text-muted">
                                                {t('expenses.paidByOn', {
                                                    name: nameOf(expense.paid_by),
                                                    date: dayFormat.format(asDate(expense.spent_on)),
                                                })}
                                            </p>
                                        </div>
                                        <span className="tabular-nums">{formatChf(expense.amount, locale)}</span>
                                    </li>
                                );
                            })}
                        </ul>
                    </section>
                );
            })}

            <ExpenseForm
                open={adding}
                household={household}
                members={members}
                categories={categories}
                online={online}
                onClose={() => setAdding(false)}
            />
        </div>
    );
}

/** Add an expense in a native modal dialog (Esc and backdrop handling for free). */
function ExpenseForm({
    open,
    household,
    members,
    categories,
    online,
    onClose,
}: {
    open: boolean;
    household: HouseholdLink;
    members: Member[];
    categories: string[];
    online: boolean;
    onClose: () => void;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const { user } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    useEffect(() => {
        if (open) {
            dialog.current?.showModal();
        } else {
            dialog.current?.close();
        }
    }, [open]);

    const field = 'rounded border border-border bg-surface-solid px-3 py-2';
    const label = 'flex flex-col gap-1 text-sm';

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-label={t('expenses.new')}
            className="m-auto w-[min(28rem,calc(100%-2rem))] rounded-lg bg-surface-solid p-0 text-fg shadow-xl backdrop:bg-black/40"
        >
            {open && (
                <Form
                    action={`/${household.slug}/expenses`}
                    method="post"
                    onSuccess={onClose}
                    disableWhileProcessing
                    className="flex flex-col gap-3 p-4"
                >
                    {({ errors, processing }) => (
                        <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                            <h2 className="font-semibold">{t('expenses.new')}</h2>

                            <label className={label}>
                                {t('expenses.what')}
                                <input
                                    type="text"
                                    name="title"
                                    required
                                    maxLength={200}
                                    dir="auto"
                                    autoFocus
                                    className={field}
                                />
                            </label>
                            {errors.title && <p className="text-sm text-danger">{serverMessage(errors.title)}</p>}

                            <div className="flex gap-3">
                                <label className={`${label} flex-1`}>
                                    {t('expenses.amount')}
                                    <input
                                        type="text"
                                        name="amount"
                                        required
                                        inputMode="decimal"
                                        placeholder="0.00"
                                        autoComplete="off"
                                        className={`${field} tabular-nums`}
                                    />
                                </label>
                                <label className={`${label} flex-1`}>
                                    {t('expenses.date')}
                                    <input
                                        type="date"
                                        name="spent_on"
                                        required
                                        defaultValue={today()}
                                        className={field}
                                    />
                                </label>
                            </div>
                            {errors.amount && <p className="text-sm text-danger">{serverMessage(errors.amount)}</p>}
                            {errors.spent_on && <p className="text-sm text-danger">{serverMessage(errors.spent_on)}</p>}

                            <label className={label}>
                                {t('expenses.category')}
                                <select name="category" defaultValue="general.other" className={field}>
                                    {groupCategories(categories).map(([group, keys]) => (
                                        // Dynamic keys from the server can't be checked at compile time, hence the casts.
                                        <optgroup key={group} label={t(`categoryGroups.${group}` as never)}>
                                            {keys.map((key) => (
                                                <option key={key} value={key}>
                                                    {t(`categories.${key}` as never)}
                                                </option>
                                            ))}
                                        </optgroup>
                                    ))}
                                </select>
                            </label>
                            {errors.category && <p className="text-sm text-danger">{serverMessage(errors.category)}</p>}

                            <label className={label}>
                                {t('expenses.paidBy')}
                                <select name="paid_by" defaultValue={user?.id} className={field}>
                                    {members.map((member) => (
                                        <option key={member.id} value={member.id}>
                                            {member.name}
                                        </option>
                                    ))}
                                </select>
                            </label>

                            <fieldset className="flex flex-col gap-1 text-sm">
                                <legend className="mb-1">{t('expenses.sharedBy')}</legend>
                                {members.map((member) => (
                                    <label key={member.id} className="flex items-center gap-2">
                                        <input type="checkbox" name="participants[]" value={member.id} defaultChecked />
                                        {member.name}
                                    </label>
                                ))}
                            </fieldset>
                            {errors.participants && (
                                <p className="text-sm text-danger">{serverMessage(errors.participants)}</p>
                            )}

                            <div className="flex justify-end gap-2">
                                <button
                                    type="button"
                                    onClick={onClose}
                                    className="rounded px-3 py-2 text-sm hover:bg-surface-muted"
                                >
                                    {t('actions.cancel')}
                                </button>
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded bg-accent px-4 py-2 text-sm font-medium text-accent-fg disabled:opacity-50"
                                >
                                    {t('actions.save')}
                                </button>
                            </div>
                        </fieldset>
                    )}
                </Form>
            )}
        </dialog>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
