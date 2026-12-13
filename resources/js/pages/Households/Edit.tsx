import { Form, Link, router, usePage } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Button } from '../../components/Button';
import { Dialog, fieldClass, labelClass } from '../../components/Dialog';
import { FieldError } from '../../components/FieldError';
import { intlLocale } from '../../i18n';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { formatChf } from '../../lib/money';
import { useOnline } from '../../lib/offline';
import type { HouseholdLink, SharedProps } from '../../types';

type Role = 'owner' | 'member';

interface MemberRow {
    id: number;
    name: string;
    role: Role;
    /** In Rappen; positive means the others owe them. */
    balance: number;
    /** Why they can't leave (a translation key), if they can't. */
    leave_problem: string | null;
    /** Recurring expenses deleted when they leave. */
    deleted_recurring: string[];
}

interface Props extends SharedProps {
    members: MemberRow[];
    is_owner: boolean;
    errors: Record<string, string | undefined>;
}

const sectionClass = 'flex flex-col gap-3 rounded-lg bg-surface p-4';

/** Name and members of the household; owners manage them, everyone may leave. */
export default function Edit() {
    const { members, is_owner, household, user, status, errors } = usePage<Props>().props;
    const [leaving, setLeaving] = useState<MemberRow | null>(null);
    const online = useOnline();
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    if (!household || !user) {
        return null;
    }

    const owners = members.filter((member) => member.role === 'owner').length;
    const changeRole = (member: MemberRow, role: Role) =>
        router.put(`/${household.slug}/members/${member.id}`, { role }, { preserveScroll: true });

    return (
        <div className="flex flex-col gap-4">
            <div className="flex items-center gap-2">
                <Link
                    href={`/${household.slug}/lists`}
                    aria-label={t('household.back')}
                    title={t('household.back')}
                    className="rounded p-1 hover:bg-surface-muted"
                >
                    <ArrowLeft className="size-5 rtl:rotate-180" aria-hidden />
                </Link>
                <h1 className="font-fancy text-xl font-semibold">{t('household.title')}</h1>
            </div>

            {status && (
                <p role="status" className="rounded bg-surface px-3 py-2 text-sm">
                    {serverMessage(status)}
                </p>
            )}
            <FieldError message={errors.role} />

            {is_owner ? (
                <Form
                    action={`/${household.slug}/settings`}
                    method="put"
                    disableWhileProcessing
                    className={sectionClass}
                >
                    {({ errors, processing }) => (
                        <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                            <label className={labelClass}>
                                {t('household.name')}
                                <input
                                    type="text"
                                    name="name"
                                    defaultValue={household.name}
                                    required
                                    maxLength={100}
                                    dir="auto"
                                    className={fieldClass}
                                />
                            </label>
                            <FieldError message={errors.name} />
                            <Button type="submit" disabled={processing} className="self-end">
                                {t('actions.save')}
                            </Button>
                        </fieldset>
                    )}
                </Form>
            ) : (
                <p className={`${sectionClass} font-semibold`} dir="auto">
                    {household.name}
                </p>
            )}

            <section aria-label={t('household.members')} className={sectionClass}>
                <h2 className="font-semibold">{t('household.members')}</h2>
                <ul className="flex flex-col divide-y divide-border">
                    {members.map((member) => {
                        const self = member.id === user.id;

                        return (
                            <li key={member.id} className="flex flex-wrap items-center justify-between gap-2 py-2">
                                <div className="min-w-0">
                                    <p className="truncate" dir="auto">
                                        {member.name}
                                        {self && <span className="text-muted"> ({t('household.you')})</span>}
                                    </p>
                                    <p className="text-sm text-muted">{t(`household.roles.${member.role}`)}</p>
                                </div>
                                <div className="flex flex-wrap gap-1">
                                    {is_owner && member.role === 'member' && (
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            disabled={!online}
                                            onClick={() => changeRole(member, 'owner')}
                                        >
                                            {t('household.makeOwner')}
                                        </Button>
                                    )}
                                    {is_owner && member.role === 'owner' && owners > 1 && (
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            disabled={!online}
                                            onClick={() => changeRole(member, 'member')}
                                        >
                                            {t('household.makeMember')}
                                        </Button>
                                    )}
                                    {(self || is_owner) && (
                                        <Button
                                            variant="danger"
                                            size="sm"
                                            disabled={!online}
                                            onClick={() => setLeaving(member)}
                                        >
                                            {self ? t('household.leave') : t('household.remove')}
                                        </Button>
                                    )}
                                </div>
                            </li>
                        );
                    })}
                </ul>
            </section>

            {is_owner && <DeleteHousehold household={household} online={online} />}

            <LeaveDialog
                member={leaving}
                self={leaving?.id === user.id}
                household={household}
                onClose={() => setLeaving(null)}
            />
        </div>
    );
}

/** What leaving (or being removed) means, then the confirmation; or why it isn't possible. */
function LeaveDialog({
    member,
    self,
    household,
    onClose,
}: {
    member: MemberRow | null;
    self: boolean;
    household: HouseholdLink;
    onClose: () => void;
}) {
    const { errors } = usePage<Props>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();
    const locale = intlLocale();

    const heading = member
        ? self
            ? t('household.confirmLeave', { household: household.name })
            : t('household.confirmRemove', { name: member.name, household: household.name })
        : '';
    const problem = member?.leave_problem ?? errors.member;

    return (
        <Dialog open={member !== null} label={heading} onClose={onClose}>
            {member && (
                <div className="flex flex-col gap-3 p-4">
                    <h2 className="font-semibold">{heading}</h2>
                    {problem ? (
                        <p className="text-sm text-danger">{serverMessage(problem)}</p>
                    ) : (
                        <ul className="flex list-disc flex-col gap-1 ps-5 text-sm">
                            <li>{t('household.consequences.access')}</li>
                            {member.balance > 0 && (
                                <li>
                                    {t('household.consequences.owed', { amount: formatChf(member.balance, locale) })}
                                </li>
                            )}
                            {member.balance < 0 && (
                                <li>
                                    {t('household.consequences.owes', { amount: formatChf(-member.balance, locale) })}
                                </li>
                            )}
                            <li>{t('household.consequences.personalList')}</li>
                            {member.deleted_recurring.length > 0 && (
                                <li>
                                    {t('household.consequences.recurring', {
                                        titles: member.deleted_recurring.join(', '),
                                    })}
                                </li>
                            )}
                        </ul>
                    )}
                    <div className="flex justify-end gap-2">
                        <Button variant="ghost" onClick={onClose}>
                            {t('actions.cancel')}
                        </Button>
                        {!problem && (
                            <Button
                                variant="dangerSolid"
                                onClick={() =>
                                    router.delete(`/${household.slug}/members/${member.id}`, { onSuccess: onClose })
                                }
                            >
                                {self ? t('household.leave') : t('household.remove')}
                            </Button>
                        )}
                    </div>
                </div>
            )}
        </Dialog>
    );
}

/** Deleting the household, confirmed by typing its name. */
function DeleteHousehold({ household, online }: { household: HouseholdLink; online: boolean }) {
    const { t } = useTranslation();

    return (
        <Form
            action={`/${household.slug}`}
            method="delete"
            errorBag="deleteHousehold"
            disableWhileProcessing
            className={`${sectionClass} border border-danger`}
        >
            {({ errors, processing }) => (
                <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                    <h2 className="font-semibold text-danger">{t('household.deleteTitle')}</h2>
                    <label className={labelClass}>
                        {t('household.deleteHint')}
                        <input
                            type="text"
                            name="name"
                            required
                            autoComplete="off"
                            placeholder={household.name}
                            dir="auto"
                            className={fieldClass}
                        />
                    </label>
                    <FieldError message={errors.name} />
                    <Button type="submit" variant="dangerSolid" disabled={processing} className="self-end">
                        {t('household.deleteTitle')}
                    </Button>
                </fieldset>
            )}
        </Form>
    );
}

Edit.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
