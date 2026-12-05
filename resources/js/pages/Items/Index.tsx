import { Form, Link, usePage } from '@inertiajs/react';
import { Trash2 } from 'lucide-react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { intlLocale } from '../../i18n';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { useOnline } from '../../lib/offline';
import { relativeTime, useNow } from '../../lib/time';
import type { HouseholdLink, SharedProps } from '../../types';

type List = 'household' | 'personal';

interface Item {
    id: number;
    name: string;
    amount: number;
    created_at: string;
}

interface Props {
    items: Item[];
    list: List;
}

function tabsFor(household: HouseholdLink): { list: List; href: string }[] {
    return [
        { list: 'household', href: `/${household.slug}/lists` },
        { list: 'personal', href: `/${household.slug}/lists/me` },
    ];
}

export default function Index({ items, list }: Props) {
    // Always set on list pages: they live under /{household}.
    const household = usePage<SharedProps>().props.household as HouseholdLink;
    const now = useNow();
    const online = useOnline();
    const { t, i18n } = useTranslation();
    const locale = intlLocale(i18n.language);
    const serverMessage = useServerMessage();
    const tabs = tabsFor(household);
    const current = tabs.find((tab) => tab.list === list) ?? tabs[0];

    return (
        <>
            <h1 className="font-fancy text-2xl font-semibold">{t('lists.title')}</h1>

            <nav className="flex gap-1 rounded-lg bg-surface-muted p-1" aria-label={t('lists.tabs')}>
                {tabs.map((tab) => (
                    <Link
                        key={tab.list}
                        href={tab.href}
                        aria-current={tab.list === list ? 'page' : undefined}
                        className={`grow rounded-md px-3 py-1.5 text-center text-sm font-medium ${
                            tab.list === list ? 'bg-surface-solid text-fg shadow-sm' : 'text-muted hover:text-fg'
                        }`}
                    >
                        {t(`lists.${tab.list}`)}
                    </Link>
                ))}
            </nav>

            <Form
                key={list}
                action={current.href}
                method="post"
                resetOnSuccess={['name', 'amount']}
                disableWhileProcessing
                className="flex flex-col gap-2 inert:opacity-50"
            >
                {({ errors, processing }) => (
                    <fieldset disabled={!online} className="flex flex-col gap-2 disabled:opacity-50">
                        <div className="flex gap-2">
                            <input
                                type="number"
                                name="amount"
                                defaultValue={1}
                                min={1}
                                max={99}
                                aria-label={t('lists.amount')}
                                className="w-16 rounded border border-border px-2 py-2"
                            />
                            <input
                                type="text"
                                name="name"
                                placeholder={t('lists.placeholder')}
                                // The user's own text keeps its direction, whatever the UI language.
                                dir="auto"
                                required
                                maxLength={100}
                                aria-label={t('lists.item')}
                                className="min-w-0 grow rounded border border-border px-3 py-2"
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                aria-label={t('lists.add')}
                                className="rounded bg-accent px-4 py-2 font-medium text-accent-fg disabled:opacity-50"
                            >
                                +
                            </button>
                        </div>
                        {errors.amount && <p className="text-sm text-danger">{serverMessage(errors.amount)}</p>}
                        {errors.name && <p className="text-sm text-danger">{serverMessage(errors.name)}</p>}
                    </fieldset>
                )}
            </Form>

            {items.length === 0 ? (
                <p className="text-muted">{t('lists.empty')}</p>
            ) : (
                <ul className="divide-y divide-border">
                    {items.map((item) => (
                        <li key={item.id} className="flex items-center gap-3 py-3">
                            <span className="w-8 text-end text-muted tabular-nums">{item.amount}×</span>
                            <div className="flex grow flex-col">
                                <span dir="auto">{item.name}</span>
                                <span className="text-xs text-muted">
                                    {relativeTime(item.created_at, now, locale, t('time.justNow'))}
                                </span>
                            </div>
                            <Link
                                href={`/${household.slug}/items/${item.id}`}
                                method="delete"
                                as="button"
                                preserveScroll
                                disabled={!online}
                                aria-label={t('lists.bought', { name: item.name })}
                                className="rounded border border-border px-3 py-1 text-sm text-muted hover:bg-surface-muted disabled:opacity-40"
                            >
                                <Trash2 className="size-5" aria-hidden />
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

// Persistent layout: header and tab bar stay mounted while navigating between pages.
Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
