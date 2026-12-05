import { Form, router, usePage } from '@inertiajs/react';
import { ArrowRightLeft, Plus } from 'lucide-react';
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
    /** Who shares the expense, each with their part (in Rappen). A transfer's only participant is its receiver. */
    participants: { id: number; join: { amount: number } }[];
}

interface Member {
    id: number;
    name: string;
}

/** A suggested payment that settles the balances. */
interface Settlement {
    from: number;
    to: number;
    /** In Rappen. */
    amount: number;
}

interface Props extends SharedProps {
    expenses: Expense[];
    /** IDs of the expenses the current user may change: recorded or paid by them. */
    editable: number[];
    settlements: Settlement[];
    members: Member[];
    /** Category keys (`group.category`) in display order. */
    categories: string[];
}

/** What the expense dialog shows: a new expense, an existing one, or nothing. */
type Editing = Expense | 'new' | null;

/** What the transfer dialog shows: an existing transfer, a new one (maybe prefilled from a settlement), or nothing. */
type TransferEditing = { transfer: Expense } | { preset: Settlement | null } | null;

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

/** A transfer's receiver: its only participant. */
function receiverOf(transfer: Expense): number {
    return transfer.participants[0]?.id ?? 0;
}

export default function Index() {
    const { expenses, editable, settlements, members, categories, household, user } = usePage<Props>().props;
    const [editing, setEditing] = useState<Editing>(null);
    const [transferring, setTransferring] = useState<TransferEditing>(null);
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

    /** A settlement from the current user's point of view. */
    const describe = (settlement: Settlement) => {
        const amount = formatChf(settlement.amount, locale);
        if (settlement.from === user?.id) {
            return t('expenses.balance.youOwe', { name: nameOf(settlement.to), amount });
        }
        if (settlement.to === user?.id) {
            return t('expenses.balance.owesYou', { name: nameOf(settlement.from), amount });
        }
        return t('expenses.balance.owes', { from: nameOf(settlement.from), to: nameOf(settlement.to), amount });
    };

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

            {expenses.length > 0 && (
                <section
                    aria-label={t('expenses.balance.title')}
                    className="flex flex-col gap-2 rounded-lg bg-surface p-3"
                >
                    {settlements.length === 0 ? (
                        <p>{t('expenses.balance.settled')}</p>
                    ) : (
                        settlements.map((settlement) => (
                            <div
                                key={`${settlement.from}-${settlement.to}`}
                                className="flex items-center justify-between gap-2"
                            >
                                <p className="font-semibold">{describe(settlement)}</p>
                                <button
                                    type="button"
                                    onClick={() => setTransferring({ preset: settlement })}
                                    disabled={!online}
                                    className="shrink-0 rounded border border-border px-3 py-1 text-sm hover:bg-surface-muted disabled:opacity-50"
                                >
                                    {t('expenses.balance.settleUp')}
                                </button>
                            </div>
                        ))
                    )}
                </section>
            )}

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
                                const transfer = expense.kind === 'transfer';
                                const Icon = transfer ? ArrowRightLeft : categoryIcon(expense.category);
                                const canEdit = online && editable.includes(expense.id);
                                const date = dayFormat.format(asDate(expense.spent_on));
                                // Only worth mentioning when not everyone shares it.
                                const sharedBy =
                                    !transfer && expense.participants.length < members.length
                                        ? expense.participants.map((participant) => nameOf(participant.id)).join(', ')
                                        : null;

                                return (
                                    <li key={expense.id}>
                                        <button
                                            type="button"
                                            onClick={() =>
                                                transfer ? setTransferring({ transfer: expense }) : setEditing(expense)
                                            }
                                            disabled={!canEdit}
                                            className="flex w-full items-center gap-3 px-3 py-2 text-start enabled:hover:bg-surface-muted disabled:cursor-default"
                                        >
                                            <span
                                                className={`flex size-9 shrink-0 items-center justify-center rounded-full text-zinc-900 ${
                                                    transfer ? 'bg-surface-muted' : 'bg-feature-expenses'
                                                }`}
                                            >
                                                <Icon className="size-5" aria-hidden />
                                            </span>
                                            <div className="min-w-0 flex-1">
                                                <p className="truncate" dir="auto">
                                                    {transfer
                                                        ? t('expenses.transfer.fromTo', {
                                                              from: nameOf(expense.paid_by),
                                                              to: nameOf(receiverOf(expense)),
                                                          })
                                                        : expense.title}
                                                </p>
                                                <p className="text-sm text-muted">
                                                    {transfer
                                                        ? `${t('expenses.transfer.title')} · ${date}`
                                                        : t('expenses.paidByOn', {
                                                              name: nameOf(expense.paid_by),
                                                              date,
                                                          })}
                                                    {sharedBy && ` · ${t('expenses.onlyFor', { names: sharedBy })}`}
                                                </p>
                                            </div>
                                            <span className={`tabular-nums ${transfer ? 'text-muted' : ''}`}>
                                                {formatChf(expense.amount, locale)}
                                            </span>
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
            <TransferForm
                editing={transferring}
                household={household}
                members={members}
                online={online}
                onClose={() => setTransferring(null)}
            />
        </div>
    );
}

/** A native modal dialog (Esc and backdrop handling for free), open while `open` is true. */
function Dialog({
    open,
    label,
    onClose,
    children,
}: {
    open: boolean;
    label: string;
    onClose: () => void;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        if (open) {
            dialog.current?.showModal();
        } else {
            dialog.current?.close();
        }
    }, [open]);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-label={label}
            className="m-auto w-[min(28rem,calc(100%-2rem))] rounded-lg bg-surface-solid p-0 text-fg shadow-xl backdrop:bg-black/40"
        >
            {open && children}
        </dialog>
    );
}

/** Delete (with confirmation) on the left, cancel and save on the right. */
function FormFooter({
    deleteAction,
    confirmText,
    processing,
    onClose,
}: {
    /** URL to DELETE; no delete button without it. */
    deleteAction: string | null;
    confirmText: string;
    processing: boolean;
    onClose: () => void;
}) {
    const [confirmDelete, setConfirmDelete] = useState(false);
    const { t } = useTranslation();

    if (confirmDelete && deleteAction) {
        return (
            <div className="flex items-center justify-between gap-2 rounded bg-danger-surface p-3">
                <span className="text-sm text-danger">{confirmText}</span>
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
                        onClick={() => router.delete(deleteAction, { onSuccess: onClose })}
                        className="rounded bg-danger px-3 py-1 text-sm text-white"
                    >
                        {t('actions.delete')}
                    </button>
                </div>
            </div>
        );
    }

    return (
        <div className="flex items-center justify-between gap-2">
            {deleteAction ? (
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
                <button type="button" onClick={onClose} className="rounded px-3 py-2 text-sm hover:bg-surface-muted">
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
    );
}

const fieldClass = 'rounded border border-border bg-surface-solid px-3 py-2';
const labelClass = 'flex flex-col gap-1 text-sm';

/** Add or change an expense. */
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
    const { user } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    const expense = editing === 'new' ? null : editing;
    const participants = expense?.participants.map((participant) => participant.id);
    const action = expense ? `/${household.slug}/expenses/${expense.id}` : `/${household.slug}/expenses`;
    const heading = expense ? t('expenses.edit') : t('expenses.new');

    return (
        <Dialog open={editing !== null} label={heading} onClose={onClose}>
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

                        <label className={labelClass}>
                            {t('expenses.what')}
                            <input
                                type="text"
                                name="title"
                                defaultValue={expense?.title ?? ''}
                                required
                                maxLength={200}
                                dir="auto"
                                autoFocus
                                className={fieldClass}
                            />
                        </label>
                        {errors.title && <p className="text-sm text-danger">{serverMessage(errors.title)}</p>}

                        <div className="flex gap-3">
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.amount')}
                                <input
                                    type="text"
                                    name="amount"
                                    defaultValue={expense ? rappenToInput(expense.amount) : ''}
                                    required
                                    inputMode="decimal"
                                    placeholder="0.00"
                                    autoComplete="off"
                                    className={`${fieldClass} tabular-nums`}
                                />
                            </label>
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.date')}
                                <input
                                    type="date"
                                    name="spent_on"
                                    required
                                    defaultValue={expense?.spent_on ?? today()}
                                    className={fieldClass}
                                />
                            </label>
                        </div>
                        {errors.amount && <p className="text-sm text-danger">{serverMessage(errors.amount)}</p>}
                        {errors.spent_on && <p className="text-sm text-danger">{serverMessage(errors.spent_on)}</p>}

                        <label className={labelClass}>
                            {t('expenses.category')}
                            <select
                                name="category"
                                defaultValue={expense?.category ?? 'general.other'}
                                className={fieldClass}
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

                        <label className={labelClass}>
                            {t('expenses.paidBy')}
                            <select name="paid_by" defaultValue={expense?.paid_by ?? user?.id} className={fieldClass}>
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

                        <FormFooter
                            deleteAction={expense ? `/${household.slug}/expenses/${expense.id}` : null}
                            confirmText={t('expenses.confirmDelete')}
                            processing={processing}
                            onClose={onClose}
                        />
                    </fieldset>
                )}
            </Form>
        </Dialog>
    );
}

/** Record a settle-up payment, or change one. */
function TransferForm({
    editing,
    household,
    members,
    online,
    onClose,
}: {
    editing: TransferEditing;
    household: HouseholdLink;
    members: Member[];
    online: boolean;
    onClose: () => void;
}) {
    const { user } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    const transfer = editing && 'transfer' in editing ? editing.transfer : null;
    const preset = editing && 'preset' in editing ? editing.preset : null;

    // Defaults: the transfer's values, else the suggestion, else "me to the first other member".
    const initialFrom = transfer?.paid_by ?? preset?.from ?? user?.id ?? members[0]?.id ?? 0;
    const initialTo =
        (transfer && receiverOf(transfer)) ||
        preset?.to ||
        members.find((member) => member.id !== initialFrom)?.id ||
        0;
    const amount = transfer?.amount ?? preset?.amount;
    const action = transfer ? `/${household.slug}/transfers/${transfer.id}` : `/${household.slug}/transfers`;
    const heading = transfer ? t('expenses.transfer.edit') : t('expenses.transfer.new');

    return (
        <Dialog open={editing !== null} label={heading} onClose={onClose}>
            <Form
                key={transfer?.id ?? `new-${preset?.from}-${preset?.to}`}
                action={action}
                method={transfer ? 'put' : 'post'}
                onSuccess={onClose}
                disableWhileProcessing
                className="flex flex-col gap-3 p-4"
            >
                {({ errors, processing }) => (
                    <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                        <h2 className="font-semibold">{heading}</h2>

                        <FromTo members={members} initialFrom={initialFrom} initialTo={initialTo} />

                        <div className="flex gap-3">
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.amount')}
                                <input
                                    type="text"
                                    name="amount"
                                    defaultValue={amount ? rappenToInput(amount) : ''}
                                    required
                                    inputMode="decimal"
                                    placeholder="0.00"
                                    autoComplete="off"
                                    className={`${fieldClass} tabular-nums`}
                                />
                            </label>
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.date')}
                                <input
                                    type="date"
                                    name="spent_on"
                                    required
                                    defaultValue={transfer?.spent_on ?? today()}
                                    className={fieldClass}
                                />
                            </label>
                        </div>
                        {errors.amount && <p className="text-sm text-danger">{serverMessage(errors.amount)}</p>}
                        {errors.spent_on && <p className="text-sm text-danger">{serverMessage(errors.spent_on)}</p>}
                        {!transfer && <p className="text-sm text-muted">{t('expenses.transfer.hint')}</p>}

                        <FormFooter
                            deleteAction={transfer ? `/${household.slug}/expenses/${transfer.id}` : null}
                            confirmText={t('expenses.transfer.confirmDelete')}
                            processing={processing}
                            onClose={onClose}
                        />
                    </fieldset>
                )}
            </Form>
        </Dialog>
    );
}

/**
 * Sender and receiver. The receiver list leaves out the sender, so nobody pays themselves.
 * Starts from the initial values on mount; the keyed form remounts it per transfer.
 */
function FromTo({ members, initialFrom, initialTo }: { members: Member[]; initialFrom: number; initialTo: number }) {
    const [from, setFrom] = useState(initialFrom);
    const [to, setTo] = useState(initialTo);
    const { t } = useTranslation();

    const changeFrom = (id: number) => {
        setFrom(id);
        // The old receiver can't be the new sender.
        if (id === to) {
            setTo(members.find((member) => member.id !== id)?.id ?? 0);
        }
    };

    return (
        <div className="flex gap-3">
            <label className={`${labelClass} flex-1`}>
                {t('expenses.transfer.from')}
                <select
                    name="from"
                    value={from}
                    onChange={(event) => changeFrom(Number(event.target.value))}
                    className={fieldClass}
                >
                    {members.map((member) => (
                        <option key={member.id} value={member.id}>
                            {member.name}
                        </option>
                    ))}
                </select>
            </label>
            <label className={`${labelClass} flex-1`}>
                {t('expenses.transfer.to')}
                <select
                    name="to"
                    value={to}
                    onChange={(event) => setTo(Number(event.target.value))}
                    className={fieldClass}
                >
                    {members
                        .filter((member) => member.id !== from)
                        .map((member) => (
                            <option key={member.id} value={member.id}>
                                {member.name}
                            </option>
                        ))}
                </select>
            </label>
        </div>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
