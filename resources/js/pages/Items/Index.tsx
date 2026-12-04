import { Form, Link, usePage } from '@inertiajs/react';
import { LogOut, Trash2, WifiOff } from 'lucide-react';

import { clearPageCaches, useOnline } from '../../lib/offline';
import { relativeTime, useNow } from '../../lib/time';

type List = 'household' | 'personal';

interface Item {
    id: number;
    name: string;
    amount: number;
    created_at: string;
}

interface Household {
    slug: string;
    name: string;
}

interface Props {
    items: Item[];
    list: List;
    household: Household;
}

interface SharedProps {
    userName: string | null;
    [key: string]: unknown;
}

function tabsFor(household: Household): { list: List; label: string; href: string }[] {
    return [
        { list: 'household', label: 'Huis', href: `/${household.slug}/lists` },
        { list: 'personal', label: 'Persönlich', href: `/${household.slug}/lists/me` },
    ];
}

export default function Index({ items, list, household }: Props) {
    const { userName } = usePage<SharedProps>().props;
    const now = useNow();
    const online = useOnline();
    const tabs = tabsFor(household);
    const current = tabs.find((tab) => tab.list === list) ?? tabs[0];

    return (
        <main className="mx-auto flex min-h-screen max-w-md flex-col gap-6 p-4 text-zinc-900">
            <header className="flex items-center justify-between gap-3">
                <h1 className="text-2xl font-semibold">Postiliste</h1>
                {userName && (
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        title="Abmelden"
                        disabled={!online}
                        onSuccess={() => void clearPageCaches()}
                        className="flex items-center gap-2 rounded p-2 text-sm text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900 disabled:opacity-40"
                    >
                        <span>{userName}</span>
                        <LogOut className="size-5" aria-hidden />
                        <span className="sr-only">Abmelden</span>
                    </Link>
                )}
            </header>

            {!online && (
                <p
                    role="status"
                    className="flex items-center gap-2 rounded bg-amber-100 px-3 py-2 text-sm text-amber-900"
                >
                    <WifiOff className="size-4 shrink-0" aria-hidden />
                    Offline: Die Liste ist evtl. nicht aktuell, Änderungen sind erst wieder online möglich.
                </p>
            )}

            <nav className="flex gap-1 rounded-lg bg-zinc-100 p-1" aria-label="Listen">
                {tabs.map((tab) => (
                    <Link
                        key={tab.list}
                        href={tab.href}
                        aria-current={tab.list === list ? 'page' : undefined}
                        className={`grow rounded-md px-3 py-1.5 text-center text-sm font-medium ${
                            tab.list === list ? 'bg-white text-zinc-900 shadow-sm' : 'text-zinc-500 hover:text-zinc-900'
                        }`}
                    >
                        {tab.label}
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
                                aria-label="Menge"
                                className="w-16 rounded border border-zinc-300 px-2 py-2"
                            />
                            <input
                                type="text"
                                name="name"
                                placeholder="Epfu?"
                                required
                                maxLength={100}
                                aria-label="Artikel"
                                className="min-w-0 grow rounded border border-zinc-300 px-3 py-2"
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                aria-label="Hinzufügen"
                                className="rounded bg-zinc-900 px-4 py-2 font-medium text-white disabled:opacity-50"
                            >
                                +
                            </button>
                        </div>
                        {errors.amount && <p className="text-sm text-red-600">{errors.amount}</p>}
                        {errors.name && <p className="text-sm text-red-600">{errors.name}</p>}
                    </fieldset>
                )}
            </Form>

            {items.length === 0 ? (
                <p className="text-zinc-500">Die Liste ist leer.</p>
            ) : (
                <ul className="divide-y divide-zinc-200">
                    {items.map((item) => (
                        <li key={item.id} className="flex items-center gap-3 py-3">
                            <span className="w-8 text-right text-zinc-500 tabular-nums">{item.amount}×</span>
                            <div className="flex grow flex-col">
                                <span>{item.name}</span>
                                <span className="text-xs text-zinc-500">{relativeTime(item.created_at, now)}</span>
                            </div>
                            <Link
                                href={`/${household.slug}/items/${item.id}`}
                                method="delete"
                                as="button"
                                preserveScroll
                                disabled={!online}
                                aria-label={`${item.name} gekauft`}
                                className="rounded border border-zinc-300 px-3 py-1 text-sm text-zinc-600 hover:bg-zinc-100 disabled:opacity-40"
                            >
                                <Trash2 className="size-5" aria-hidden />
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </main>
    );
}
