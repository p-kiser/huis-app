import { usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

import { intlLocale } from '../../i18n';
import { useMemberName } from '../../lib/expenses';
import type { Member, Settlement } from '../../lib/expenses';
import { formatChf } from '../../lib/money';
import type { SharedProps } from '../../types';
import { Button } from '../Button';

/** Who owes whom, from the current user's point of view, with "settle up" per payment. */
export function BalanceCard({
    settlements,
    members,
    online,
    onSettleUp,
}: {
    settlements: Settlement[];
    members: Member[];
    online: boolean;
    onSettleUp: (settlement: Settlement) => void;
}) {
    const { user } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const locale = intlLocale();
    const memberName = useMemberName();
    const nameOf = (id: number) =>
        memberName(
            members.find((member) => member.id === id),
            true,
        );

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
        <section aria-label={t('expenses.balance.title')} className="flex flex-col gap-2 rounded-lg bg-surface p-3">
            {settlements.length === 0 ? (
                <p>{t('expenses.balance.settled')}</p>
            ) : (
                settlements.map((settlement) => (
                    <div
                        key={`${settlement.from}-${settlement.to}`}
                        className="flex items-center justify-between gap-2"
                    >
                        <p className="font-semibold">{describe(settlement)}</p>
                        <Button
                            variant="outline"
                            size="sm"
                            onClick={() => onSettleUp(settlement)}
                            disabled={!online}
                            className="shrink-0"
                        >
                            {t('expenses.balance.settleUp')}
                        </Button>
                    </div>
                ))
            )}
        </section>
    );
}
