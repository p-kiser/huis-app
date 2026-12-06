import { Link, usePage } from '@inertiajs/react';
import { ArrowRightLeft, Plus, Repeat } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Button, buttonClass } from '../../components/Button';
import { BalanceCard } from '../../components/expenses/BalanceCard';
import { ExpenseForm } from '../../components/expenses/ExpenseForm';
import type { ExpenseEditing } from '../../components/expenses/ExpenseForm';
import { TransferForm } from '../../components/expenses/TransferForm';
import type { TransferEditing } from '../../components/expenses/TransferForm';
import { intlLocale } from '../../i18n';
import AppLayout from '../../layouts/AppLayout';
import { categoryIcon } from '../../lib/categories';
import { asDate, byMonth, receiverOf } from '../../lib/expenses';
import type { Expense, Member, Settlement } from '../../lib/expenses';
import { formatChf } from '../../lib/money';
import { useOnline } from '../../lib/offline';
import type { SharedProps } from '../../types';

interface Props extends SharedProps {
    expenses: Expense[];
    /** IDs of the expenses the current user may change: recorded or paid by them. */
    editable: number[];
    settlements: Settlement[];
    members: Member[];
    /** Category keys (`group.category`) in display order. */
    categories: string[];
}

export default function Index() {
    const { expenses, editable, settlements, members, categories, household } = usePage<Props>().props;
    const [editing, setEditing] = useState<ExpenseEditing>(null);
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

    return (
        <div className="flex flex-col gap-4 p-4">
            <div className="flex items-center justify-between">
                <h1 className="font-fancy text-xl font-semibold">{t('expenses.title')}</h1>
                <div className="flex gap-2">
                    <Link
                        href={`/${household.slug}/expenses/recurring`}
                        aria-label={t('expenses.recurring.title')}
                        title={t('expenses.recurring.title')}
                        className={buttonClass('outline')}
                    >
                        <Repeat className="size-4" aria-hidden />
                    </Link>
                    <Button onClick={() => setEditing('new')} disabled={!online}>
                        <Plus className="size-4" aria-hidden />
                        {t('expenses.new')}
                    </Button>
                </div>
            </div>

            {expenses.length > 0 && (
                <BalanceCard
                    settlements={settlements}
                    members={members}
                    online={online}
                    onSettleUp={(settlement) => setTransferring({ preset: settlement })}
                />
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
                                                <p className="flex items-center gap-1" dir="auto">
                                                    <span className="truncate">
                                                        {transfer
                                                            ? t('expenses.transfer.fromTo', {
                                                                  from: nameOf(expense.paid_by),
                                                                  to: nameOf(receiverOf(expense)),
                                                              })
                                                            : expense.title}
                                                    </span>
                                                    {expense.recurring_id && (
                                                        <Repeat
                                                            className="size-3 shrink-0 text-muted"
                                                            aria-label={t('expenses.recurring.generated')}
                                                        />
                                                    )}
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

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
