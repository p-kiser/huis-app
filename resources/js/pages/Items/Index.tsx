interface Item {
    id: number;
    name: string;
    amount: number;
}

interface Props {
    items: Item[];
}

// Placeholder: list only.
export default function Index({ items }: Props) {
    return (
        <main className="mx-auto max-w-md p-6">
            <h1 className="mb-4 text-xl font-semibold">Einkaufsliste</h1>
            <ul>
                {items.map((item) => (
                    <li key={item.id}>
                        {item.amount} × {item.name}
                    </li>
                ))}
            </ul>
        </main>
    );
}
