import { Form, router, usePage } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { intlLocale } from '../../i18n';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { categoryIcon, groupCategories } from '../../lib/categories';
import { formatChf, rappenToInput } from '../../lib/money';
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
    /** Who shares the expense, each with their part (in Rappen). */
    participants: { id: number; join: { amount: number } }[];
}

interface Member {
    id: number;
    name: string;
}

interface Props extends SharedProps {
    expenses: Expense[];
    /** IDs of the expenses the current user may change: recorded or paid by them. */
    editable: number[];
    members: Member[];
    /** Category keys (`group.category`) in display order. */
    categories: string[];
}

/** What the dialog shows: a new expense, an existing one, or nothing. */
type Editing = Expense | 'new' | null;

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
    const { expenses, editable, members, categories, household } = usePage<Props>().props;
    const [editing, setEditing] = useState<Editing>(null);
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
                    onClick={() => setEditing('new')}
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
                                const canEdit = online && editable.includes(expense.id);
                                // Only worth mentioning when not everyone shares it.
                                const sharedBy =
                                    expense.participants.length < members.length
                                        ? expense.participants.map((participant) => nameOf(participant.id)).join(', ')
                                        : null;

                                return (
                                    <li key={expense.id}>
                                        <button
                                            type="button"
                                            onClick={() => setEditing(expense)}
                                            disabled={!canEdit}
                                            className="flex w-full items-center gap-3 px-3 py-2 text-start enabled:hover:bg-surface-muted disabled:cursor-default"
                                        >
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
                                                    {sharedBy && ` · ${t('expenses.onlyFor', { names: sharedBy })}`}
                                                </p>
                                            </div>
                                            <span className="tabular-nums">{formatChf(expense.amount, locale)}</span>
                                        </button>
                                    </li>
                                );
                            })}
                        </ul>
                    </section>
                );
            })}

            <ExpenseForm
                editing={editing}
                household={household}
                members={members}
                categories={categories}
                online={online}
                onClose={() => setEditing(null)}
            />
        </div>
    );
}

/** Add or change an expense in a native modal dialog (Esc and backdrop handling for free). */
function ExpenseForm({
    editing,
    household,
    members,
    categories,
    online,
    onClose,
}: {
    editing: Editing;
    household: HouseholdLink;
    members: Member[];
    categories: string[];
    online: boolean;
    onClose: () => void;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const [confirmDelete, setConfirmDelete] = useState(false);
    const { user } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    const expense = editing === 'new' ? null : editing;
    const participants = expense?.participants.map((participant) => participant.id);

    useEffect(() => {
        if (editing) {
            setConfirmDelete(false);
            dialog.current?.showModal();
        } else {
            dialog.current?.close();
        }
    }, [editing]);

    const action = expense ? `/${household.slug}/expenses/${expense.id}` : `/${household.slug}/expenses`;
    const heading = expense ? t('expenses.edit') : t('expenses.new');

    const field = 'rounded border border-border bg-surface-solid px-3 py-2';
    const label = 'flex flex-col gap-1 text-sm';

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-label={heading}
            className="m-auto w-[min(28rem,calc(100%-2rem))] rounded-lg bg-surface-solid p-0 text-fg shadow-xl backdrop:bg-black/40"
        >
            {editing && (
                <Form
                    // A fresh form per expense, so the fields start with that expense's values.
                    key={expense?.id ?? 'new'}
                    action={action}
                    method={expense ? 'put' : 'post'}
                    onSuccess={onClose}
                    disableWhileProcessing
                    className="flex flex-col gap-3 p-4"
                >
                    {({ errors, processing }) => (
                        <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                            <h2 className="font-semibold">{heading}</h2>

                            <label className={label}>
                                {t('expenses.what')}
                                <input
                                    type="text"
                                    name="title"
                                    defaultValue={expense?.title ?? ''}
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
                                        defaultValue={expense ? rappenToInput(expense.amount) : ''}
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
                                        defaultValue={expense?.spent_on ?? today()}
                                        className={field}
                                    />
                                </label>
                            </div>
                            {errors.amount && <p className="text-sm text-danger">{serverMessage(errors.amount)}</p>}
                            {errors.spent_on && <p className="text-sm text-danger">{serverMessage(errors.spent_on)}</p>}

                            <label className={label}>
                                {t('expenses.category')}
                                <select
                                    name="category"
                                    defaultValue={expense?.category ?? 'general.other'}
                                    className={field}
                                >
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
                                <select name="paid_by" defaultValue={expense?.paid_by ?? user?.id} className={field}>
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
                                        <input
                                            type="checkbox"
                                            name="participants[]"
                                            value={member.id}
                                            defaultChecked={participants?.includes(member.id) ?? true}
                                        />
                                        {member.name}
                                    </label>
                                ))}
                            </fieldset>
                            {errors.participants && (
                                <p className="text-sm text-danger">{serverMessage(errors.participants)}</p>
                            )}

                            {confirmDelete ? (
                                <div className="flex items-center justify-between gap-2 rounded bg-danger-surface p-3">
                                    <span className="text-sm text-danger">{t('expenses.confirmDelete')}</span>
                                    <div className="flex gap-2">
                                        <button
                                            type="button"
                                            onClick={() => setConfirmDelete(false)}
                                            className="rounded px-3 py-1 text-sm hover:bg-danger-surface"
                                        >
                                            {t('actions.no')}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => router.delete(action, { onSuccess: onClose })}
                                            className="rounded bg-danger px-3 py-1 text-sm text-white"
                                        >
                                            {t('actions.delete')}
                                        </button>
                                    </div>
                                </div>
                            ) : (
                                <div className="flex items-center justify-between gap-2">
                                    {expense ? (
                                        <button
                                            type="button"
                                            onClick={() => setConfirmDelete(true)}
                                            className="rounded px-3 py-2 text-sm text-danger hover:bg-danger-surface"
                                        >
                                            {t('actions.delete')}
                                        </button>
                                    ) : (
                                        <span />
                                    )}
                                    <div className="flex gap-2">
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
                                </div>
                            )}
                        </fieldset>
                    )}
                </Form>
            )}
        </dialog>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
