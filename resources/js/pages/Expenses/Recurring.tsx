import { Form, Link, usePage } from '@inertiajs/react';
import { ArrowLeft, Plus } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Dialog, FormFooter, fieldClass, labelClass } from '../../components/Dialog';
import { ExpenseFields } from '../../components/ExpenseFields';
import { intlLocale } from '../../i18n';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { categoryIcon } from '../../lib/categories';
import { asDate, today } from '../../lib/expenses';
import type { Member } from '../../lib/expenses';
import { formatChf, rappenToInput } from '../../lib/money';
import { useOnline } from '../../lib/offline';
import type { HouseholdLink, SharedProps } from '../../types';

interface Recurring {
    id: number;
    title: string;
    /** In Rappen. */
    amount: number;
    category: string;
    paid_by: number;
    interval: 'monthly' | 'yearly';
    /** `YYYY-MM-DD`; later occurrences fall on the same day (and month, if yearly). */
    starts_on: string;
    ends_on: string | null;
    participants: { id: number }[];
}

interface Props extends SharedProps {
    recurring: Recurring[];
    /** IDs the current user may change: recorded or paid by them. */
    editable: number[];
    members: Member[];
    categories: string[];
}

type Editing = Recurring | 'new' | null;

export default function RecurringIndex() {
    const { recurring, editable, members, categories, household } = usePage<Props>().props;
    const [editing, setEditing] = useState<Editing>(null);
    const online = useOnline();
    const { t } = useTranslation();
    const locale = intlLocale();

    if (!household) {
        return null;
    }

    const nameOf = (id: number) => members.find((member) => member.id === id)?.name ?? '?';
    const dayMonth = new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long' });
    const fullDate = new Intl.DateTimeFormat(locale, { dateStyle: 'medium' });

    /** "Monthly on the 1st", "Yearly on 15 March", plus the end if there is one. */
    const schedule = (template: Recurring) => {
        const start = asDate(template.starts_on);
        const when =
            template.interval === 'monthly'
                ? t('expenses.recurring.monthlyOn', { day: start.getDate() })
                : t('expenses.recurring.yearlyOn', { date: dayMonth.format(start) });
        return template.ends_on
            ? `${when} · ${t('expenses.recurring.until', { date: fullDate.format(asDate(template.ends_on)) })}`
            : when;
    };

    return (
        <div className="flex flex-col gap-4 p-4">
            <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                    <Link
                        href={`/${household.slug}/expenses`}
                        aria-label={t('expenses.title')}
                        title={t('expenses.title')}
                        className="rounded p-1 hover:bg-surface-muted"
                    >
                        <ArrowLeft className="size-5 rtl:rotate-180" aria-hidden />
                    </Link>
                    <h1 className="font-fancy text-xl font-semibold">{t('expenses.recurring.title')}</h1>
                </div>
                <button
                    type="button"
                    onClick={() => setEditing('new')}
                    disabled={!online}
                    aria-label={t('expenses.recurring.new')}
                    title={t('expenses.recurring.new')}
                    className="flex items-center rounded bg-accent px-3 py-2 text-accent-fg disabled:opacity-50"
                >
                    <Plus className="size-4" aria-hidden />
                </button>
            </div>

            {recurring.length === 0 ? (
                <p className="text-muted">{t('expenses.recurring.empty')}</p>
            ) : (
                <ul className="flex flex-col divide-y divide-border rounded-lg bg-surface">
                    {recurring.map((template) => {
                        const Icon = categoryIcon(template.category);

                        return (
                            <li key={template.id}>
                                <button
                                    type="button"
                                    onClick={() => setEditing(template)}
                                    disabled={!online || !editable.includes(template.id)}
                                    className="flex w-full items-center gap-3 px-3 py-2 text-start enabled:hover:bg-surface-muted disabled:cursor-default"
                                >
                                    <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-feature-expenses text-zinc-900">
                                        <Icon className="size-5" aria-hidden />
                                    </span>
                                    <div className="min-w-0 flex-1">
                                        <p className="truncate" dir="auto">
                                            {template.title}
                                        </p>
                                        <p className="text-sm text-muted">
                                            {schedule(template)} · {nameOf(template.paid_by)}
                                        </p>
                                    </div>
                                    <span className="tabular-nums">{formatChf(template.amount, locale)}</span>
                                </button>
                            </li>
                        );
                    })}
                </ul>
            )}

            <RecurringForm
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

function RecurringForm({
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
    const { t } = useTranslation();
    const serverMessage = useServerMessage();

    const template = editing === 'new' ? null : editing;
    const base = `/${household.slug}/expenses/recurring`;
    const action = template ? `${base}/${template.id}` : base;
    const heading = template ? t('expenses.recurring.edit') : t('expenses.recurring.new');

    return (
        <Dialog open={editing !== null} label={heading} onClose={onClose}>
            <Form
                key={template?.id ?? 'new'}
                action={action}
                method={template ? 'put' : 'post'}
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
                                defaultValue={template?.title ?? ''}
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
                                    defaultValue={template ? rappenToInput(template.amount) : ''}
                                    required
                                    inputMode="decimal"
                                    placeholder="0.00"
                                    autoComplete="off"
                                    className={`${fieldClass} tabular-nums`}
                                />
                            </label>
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.recurring.interval')}
                                <select
                                    name="interval"
                                    defaultValue={template?.interval ?? 'monthly'}
                                    className={fieldClass}
                                >
                                    <option value="monthly">{t('expenses.recurring.monthly')}</option>
                                    <option value="yearly">{t('expenses.recurring.yearly')}</option>
                                </select>
                            </label>
                        </div>
                        {errors.amount && <p className="text-sm text-danger">{serverMessage(errors.amount)}</p>}
                        {errors.interval && <p className="text-sm text-danger">{serverMessage(errors.interval)}</p>}

                        <div className="flex gap-3">
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.recurring.startsOn')}
                                <input
                                    type="date"
                                    name="starts_on"
                                    required
                                    defaultValue={template?.starts_on ?? today()}
                                    className={fieldClass}
                                />
                            </label>
                            <label className={`${labelClass} flex-1`}>
                                {t('expenses.recurring.endsOn')}
                                <input
                                    type="date"
                                    name="ends_on"
                                    defaultValue={template?.ends_on ?? ''}
                                    className={fieldClass}
                                />
                            </label>
                        </div>
                        {errors.starts_on && <p className="text-sm text-danger">{serverMessage(errors.starts_on)}</p>}
                        {errors.ends_on && <p className="text-sm text-danger">{serverMessage(errors.ends_on)}</p>}

                        <ExpenseFields
                            members={members}
                            categories={categories}
                            category={template?.category}
                            paidBy={template?.paid_by}
                            participants={template?.participants.map((participant) => participant.id)}
                            errors={errors}
                        />

                        <p className="text-sm text-muted">
                            {template ? t('expenses.recurring.hintEdit') : t('expenses.recurring.hintNew')}
                        </p>

                        <FormFooter
                            deleteAction={template ? `${base}/${template.id}` : null}
                            confirmText={t('expenses.recurring.confirmDelete')}
                            processing={processing}
                            onClose={onClose}
                        />
                    </fieldset>
                )}
            </Form>
        </Dialog>
    );
}

RecurringIndex.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
