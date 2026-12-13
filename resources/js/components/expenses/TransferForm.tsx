import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import type { Expense, Member, Settlement } from '../../lib/expenses';
import { receiverOf, today, useMemberName } from '../../lib/expenses';
import { rappenToInput } from '../../lib/money';
import type { HouseholdLink, SharedProps } from '../../types';
import { Dialog, FormFooter, fieldClass, labelClass } from '../Dialog';
import { FieldError } from '../FieldError';

/** What the transfer dialog shows: an existing transfer, a new one (maybe prefilled from a settlement), or nothing. */
export type TransferEditing = { transfer: Expense } | { preset: Settlement | null } | null;

/** Record a settle-up payment, or change one. */
export function TransferForm({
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

    const transfer = editing && 'transfer' in editing ? editing.transfer : null;
    const preset = editing && 'preset' in editing ? editing.preset : null;

    // Defaults: the transfer's values, else the suggestion, else "me to the first other member".
    const initialFrom = transfer?.paid_by ?? preset?.from ?? user?.id ?? 0;
    const initialTo =
        (transfer && receiverOf(transfer)) ||
        preset?.to ||
        members.find((member) => member.active && member.id !== initialFrom)?.id ||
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

                        <FromTo
                            // Former members only to settle up with them (a suggestion or the transfer itself).
                            members={members.filter(
                                (member) => member.active || member.id === initialFrom || member.id === initialTo,
                            )}
                            initialFrom={initialFrom}
                            initialTo={initialTo}
                        />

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
                        <FieldError message={errors.amount} />
                        <FieldError message={errors.spent_on} />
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
    const memberName = useMemberName();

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
                            {memberName(member, true)}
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
                                {memberName(member, true)}
                            </option>
                        ))}
                </select>
            </label>
        </div>
    );
}
