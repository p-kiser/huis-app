import { ArrowRightLeft, Repeat } from 'lucide-react';
import { useTranslation } from 'react-i18next';

import { intlLocale } from '../../i18n';
import { categoryIcon } from '../../lib/categories';
import { asDate, receiverOf, useMemberName } from '../../lib/expenses';
import type { Expense, Member } from '../../lib/expenses';
import { formatChf } from '../../lib/money';

/** One expense or transfer in the list; a button for those the user may change. */
export function ExpenseRow({
    expense,
    members,
    canEdit,
    onOpen,
}: {
    expense: Expense;
    members: Member[];
    canEdit: boolean;
    onOpen: () => void;
}) {
    const { t } = useTranslation();
    const locale = intlLocale();
    const memberName = useMemberName();
    const nameOf = (id: number) => memberName(members.find((member) => member.id === id));

    const transfer = expense.kind === 'transfer';
    const Icon = transfer ? ArrowRightLeft : categoryIcon(expense.category);
    const date = new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short' }).format(asDate(expense.spent_on));
    // Only worth mentioning when not everyone shares it.
    const everyone = members.filter((member) => member.active).length;
    const sharedBy =
        !transfer && expense.participants.length !== everyone
            ? expense.participants.map((participant) => nameOf(participant.id)).join(', ')
            : null;
    // Any member may record or change what others paid: say who, unless it was the payer.
    const recordedBy = expense.created_by !== expense.paid_by ? nameOf(expense.created_by) : null;
    const changedBy =
        expense.updated_by !== null && expense.updated_by !== expense.created_by ? nameOf(expense.updated_by) : null;

    return (
        <li>
            <button
                type="button"
                onClick={onOpen}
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
                            : t('expenses.paidByOn', { name: nameOf(expense.paid_by), date })}
                        {sharedBy && ` · ${t('expenses.onlyFor', { names: sharedBy })}`}
                        {recordedBy && ` · ${t('expenses.recordedBy', { name: recordedBy })}`}
                        {changedBy && ` · ${t('expenses.changedBy', { name: changedBy })}`}
                    </p>
                </div>
                <span className={`tabular-nums ${transfer ? 'text-muted' : ''}`}>
                    {formatChf(expense.amount, locale)}
                </span>
            </button>
        </li>
    );
}
