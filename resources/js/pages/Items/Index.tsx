import { Form, Link, usePage } from '@inertiajs/react';
import { LogOut, Trash2 } from 'lucide-react';

interface Item {
    id: number;
    name: string;
    amount: number;
}

interface Props {
    items: Item[];
}

interface SharedProps {
    userName: string | null;
    [key: string]: unknown;
}

export default function Index({ items }: Props) {
    const { userName } = usePage<SharedProps>().props;

    return (
        <main className="mx-auto flex min-h-screen max-w-md flex-col gap-6 p-4 text-zinc-900">
            <h1 className="text-2xl font-semibold">Postiliste</h1>

            <Form
                action="/items"
                method="post"
                resetOnSuccess={['name', 'amount']}
                disableWhileProcessing
                className="flex flex-col gap-2 inert:opacity-50"
            >
                {({ errors, processing }) => (
                    <>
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
                                className="rounded bg-zinc-900 px-4 py-2 font-medium text-white disabled:opacity-50"
                            >
                                +
                            </button>
                        </div>
                        {errors.amount && <p className="text-sm text-red-600">{errors.amount}</p>}
                        {errors.name && <p className="text-sm text-red-600">{errors.name}</p>}
                    </>
                )}
            </Form>

            {items.length === 0 ? (
                <p className="text-zinc-500">Die Liste ist leer.</p>
            ) : (
                <ul className="divide-y divide-zinc-200">
                    {items.map((item) => (
                        <li key={item.id} className="flex items-center gap-3 py-3">
                            <span className="w-8 text-right text-zinc-500 tabular-nums">{item.amount}×</span>
                            <span className="grow">{item.name}</span>
                            <Link
                                href={`/items/${item.id}`}
                                method="delete"
                                as="button"
                                preserveScroll
                                aria-label={`${item.name} gekauft`}
                                className="rounded border border-zinc-300 px-3 py-1 text-sm text-zinc-600 hover:bg-zinc-100"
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
