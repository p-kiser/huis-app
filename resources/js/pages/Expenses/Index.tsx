import { Link, usePage } from '@inertiajs/react';
import { ChevronLeft, ChevronRight, Plus, Repeat } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Button, buttonClass } from '../../components/Button';
import { BalanceCard } from '../../components/expenses/BalanceCard';
import { ExpenseForm } from '../../components/expenses/ExpenseForm';
import { ExpenseRow } from '../../components/expenses/ExpenseRow';
import type { ExpenseEditing } from '../../components/expenses/ExpenseForm';
import { TransferForm } from '../../components/expenses/TransferForm';
import type { TransferEditing } from '../../components/expenses/TransferForm';
import { intlLocale } from '../../i18n';
import AppLayout from '../../layouts/AppLayout';
import { asDate } from '../../lib/expenses';
import type { Expense, Member, Settlement } from '../../lib/expenses';
import { formatChf } from '../../lib/money';
import { useOnline } from '../../lib/offline';
import type { SharedProps } from '../../types';

interface Props extends SharedProps {
    /** The month shown, `YYYY-MM`. */
    month: string;
    previous: string;
    /** Null for the current month: nothing to page to in the future. */
    next: string | null;
    expenses: Expense[];
    /** IDs of the expenses the current user may change: recorded or paid by them. */
    editable: number[];
    settlements: Settlement[];
    members: Member[];
    /** Category keys (`group.category`) in display order. */
    categories: string[];
}

export default function Index() {
    const { month, previous, next, expenses, editable, settlements, members, categories, household } =
        usePage<Props>().props;
    const [editing, setEditing] = useState<ExpenseEditing>(null);
    const [transferring, setTransferring] = useState<TransferEditing>(null);
    const online = useOnline();
    const { t } = useTranslation();
    const locale = intlLocale();

    if (!household) {
        return null;
    }

    const base = `/${household.slug}/expenses`;
    const monthName = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' }).format(asDate(`${month}-01`));
    // Transfers move money between members; they aren't spending.
    const total = expenses
        .filter((expense) => expense.kind === 'expense')
        .reduce((sum, expense) => sum + expense.amount, 0);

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

            <BalanceCard
                settlements={settlements}
                members={members}
                online={online}
                onSettleUp={(settlement) => setTransferring({ preset: settlement })}
            />

            <section aria-label={monthName} className="flex flex-col gap-1">
                <div className="flex items-center justify-between gap-2 px-1">
                    <Link
                        href={`${base}?month=${previous}`}
                        preserveScroll
                        aria-label={t('expenses.previousMonth')}
                        title={t('expenses.previousMonth')}
                        className={buttonClass('ghost', 'sm')}
                    >
                        <ChevronLeft className="size-4 rtl:rotate-180" aria-hidden />
                    </Link>
                    <h2 className="flex flex-col items-center text-sm">
                        <span className="font-semibold">{monthName}</span>
                        <span className="text-muted tabular-nums">{formatChf(total, locale)}</span>
                    </h2>
                    {next ? (
                        <Link
                            href={`${base}?month=${next}`}
                            preserveScroll
                            aria-label={t('expenses.nextMonth')}
                            title={t('expenses.nextMonth')}
                            className={buttonClass('ghost', 'sm')}
                        >
                            <ChevronRight className="size-4 rtl:rotate-180" aria-hidden />
                        </Link>
                    ) : (
                        // Keeps the month name centered.
                        <span className="w-10" />
                    )}
                </div>

                {expenses.length === 0 ? (
                    <p className="px-1 text-muted">{t('expenses.emptyMonth')}</p>
                ) : (
                    <ul className="flex flex-col divide-y divide-border rounded-lg bg-surface">
                        {expenses.map((expense) => (
                            <ExpenseRow
                                key={expense.id}
                                expense={expense}
                                members={members}
                                canEdit={online && editable.includes(expense.id)}
                                onOpen={() =>
                                    expense.kind === 'transfer'
                                        ? setTransferring({ transfer: expense })
                                        : setEditing(expense)
                                }
                            />
                        ))}
                    </ul>
                )}
            </section>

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
