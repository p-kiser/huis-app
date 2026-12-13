import { Form } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

import type { Expense, Member } from '../../lib/expenses';
import { today } from '../../lib/expenses';
import { rappenToInput } from '../../lib/money';
import type { HouseholdLink } from '../../types';
import { Dialog, FormFooter, fieldClass, labelClass } from '../Dialog';
import { ExpenseFields } from '../ExpenseFields';
import { FieldError } from '../FieldError';

/** What the expense dialog shows: a new expense, an existing one, or nothing. */
export type ExpenseEditing = Expense | 'new' | null;

/** Add or change an expense. */
export function ExpenseForm({
    editing,
    household,
    members,
    categories,
    online,
    onClose,
}: {
    editing: ExpenseEditing;
    household: HouseholdLink;
    members: Member[];
    categories: string[];
    online: boolean;
    onClose: () => void;
}) {
    const { t } = useTranslation();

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
                        <FieldError message={errors.title} />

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
                        <FieldError message={errors.amount} />
                        <FieldError message={errors.spent_on} />

                        <ExpenseFields
                            // Former members only where they already are, so the expense can still be corrected.
                            members={members.filter(
                                (member) =>
                                    member.active ||
                                    member.id === expense?.paid_by ||
                                    participants?.includes(member.id),
                            )}
                            categories={categories}
                            category={expense?.category}
                            paidBy={expense?.paid_by}
                            participants={participants}
                            errors={errors}
                        />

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
