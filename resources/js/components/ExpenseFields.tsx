import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { useServerMessage } from '../i18n/serverMessages';
import { categoryGroup, categoryIcon, groupCategories, isOther } from '../lib/categories';
import type { Member } from '../lib/expenses';
import type { SharedProps } from '../types';
import { fieldClass, labelClass } from './Dialog';

/** Category, "paid by" and "shared by": the same for expenses and recurring expenses. */
export function ExpenseFields({
    members,
    categories,
    category,
    paidBy,
    participants,
    errors,
}: {
    members: Member[];
    /** Category keys (`group.category`) in display order. */
    categories: string[];
    category?: string | null;
    paidBy?: number;
    /** Checked participants; everyone when not given. */
    participants?: number[];
    errors: Record<string, string | undefined>;
}) {
    const { user } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const serverMessage = useServerMessage();
    // Controlled, so the icon next to the select follows the choice.
    const [selected, setSelected] = useState(category ?? 'general.other');
    const SelectedIcon = categoryIcon(selected);

    // Dynamic keys from the server can't be checked at compile time, hence the casts.
    const groupName = (group: string): string => t(`categoryGroups.${group}` as never);
    const categoryName = (key: string): string => t(`categories.${key}` as never);
    // A group's "Andere" alone doesn't say which one, so it gets the group's name.
    const label = (key: string) =>
        isOther(key)
            ? t('expenses.otherIn', { group: groupName(categoryGroup(key)), name: categoryName(key) })
            : categoryName(key);

    return (
        <>
            <label className={labelClass}>
                {t('expenses.category')}
                <div className="flex items-center gap-2">
                    <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-feature-expenses text-zinc-900">
                        <SelectedIcon className="size-5" aria-hidden />
                    </span>
                    <select
                        name="category"
                        value={selected}
                        onChange={(event) => setSelected(event.target.value)}
                        className={`${fieldClass} min-w-0 flex-1`}
                    >
                        {groupCategories(categories).map(([group, keys]) => (
                            <optgroup key={group} label={groupName(group)}>
                                {keys.map((key) => (
                                    <option key={key} value={key}>
                                        {label(key)}
                                    </option>
                                ))}
                            </optgroup>
                        ))}
                    </select>
                </div>
            </label>
            {errors.category && <p className="text-sm text-danger">{serverMessage(errors.category)}</p>}

            <label className={labelClass}>
                {t('expenses.paidBy')}
                <select name="paid_by" defaultValue={paidBy ?? user?.id} className={fieldClass}>
                    {members.map((member) => (
                        <option key={member.id} value={member.id}>
                            {member.name}
                        </option>
                    ))}
                </select>
            </label>

            <fieldset className="flex flex-col gap-1 text-sm">
                <legend className="mb-1">{t('expenses.sharedBy')}</legend>
                {members.map((member) => (
                    <label key={member.id} className="flex items-center gap-2">
                        <input
                            type="checkbox"
                            name="participants[]"
                            value={member.id}
                            defaultChecked={participants?.includes(member.id) ?? true}
                        />
                        {member.name}
                    </label>
                ))}
            </fieldset>
            {errors.participants && <p className="text-sm text-danger">{serverMessage(errors.participants)}</p>}
        </>
    );
}
