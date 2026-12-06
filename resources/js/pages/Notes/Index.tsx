import {
    DndContext,
    KeyboardSensor,
    PointerSensor,
    TouchSensor,
    closestCenter,
    useSensor,
    useSensors,
} from '@dnd-kit/core';
import type { DragEndEvent } from '@dnd-kit/core';
import { SortableContext, arrayMove, rectSortingStrategy, sortableKeyboardCoordinates } from '@dnd-kit/sortable';
import { router, usePage } from '@inertiajs/react';
import { Columns2, LayoutDashboard, Plus } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { NoteCard, mosaicSize } from '../../components/notes/NoteCard';
import { NoteEditor } from '../../components/notes/NoteEditor';
import AppLayout from '../../layouts/AppLayout';
import { noteColorStyles, noteColors } from '../../lib/noteColors';
import type { NoteColor } from '../../lib/noteColors';
import type { Editing, Note } from '../../lib/notes';
import { useOnline } from '../../lib/offline';
import type { HouseholdLink, SharedProps } from '../../types';

type Layout = 'columns' | 'mosaic';

/** The chosen layout, remembered in this browser. Storage can be unavailable (private mode). */
function useLayout(): [Layout, (layout: Layout) => void] {
    const [layout, setLayout] = useState<Layout>(() => {
        try {
            return localStorage.getItem('notes-layout') === 'mosaic' ? 'mosaic' : 'columns';
        } catch {
            return 'columns';
        }
    });

    return [
        layout,
        (next) => {
            setLayout(next);
            try {
                localStorage.setItem('notes-layout', next);
            } catch {
                // Not remembered, but still switched.
            }
        },
    ];
}

export default function Index({ notes: serverNotes }: { notes: Note[] }) {
    const household = usePage<SharedProps>().props.household as HouseholdLink;
    const online = useOnline();
    const { t } = useTranslation();
    const [editing, setEditing] = useState<Editing>(null);
    const [filter, setFilter] = useState<NoteColor | null>(null);
    const [layout, setLayout] = useLayout();

    // Local copy, so a dropped card stays in place right away (optimistic update);
    // replaced whenever the server sends the notes again.
    const [notes, setNotes] = useState(serverNotes);
    useEffect(() => setNotes(serverNotes), [serverNotes]);

    // Only offer filters for colors that are actually used.
    const usedColors = noteColors.filter((color) => notes.some((note) => note.color === color));
    const visible = filter ? notes.filter((note) => note.color === filter) : notes;

    return (
        <>
            <div className="flex items-center justify-between gap-2">
                <h1 className="font-fancy grow text-2xl font-semibold">{t('notes.title')}</h1>
                <button
                    type="button"
                    onClick={() => setLayout(layout === 'columns' ? 'mosaic' : 'columns')}
                    aria-label={layout === 'columns' ? t('notes.showMosaic') : t('notes.showColumns')}
                    title={layout === 'columns' ? t('notes.showMosaic') : t('notes.showColumns')}
                    className="rounded-full p-2 text-muted hover:bg-surface-muted"
                >
                    {layout === 'columns' ? (
                        <LayoutDashboard className="size-5" aria-hidden />
                    ) : (
                        <Columns2 className="size-5" aria-hidden />
                    )}
                </button>
                <button
                    type="button"
                    onClick={() => setEditing('new')}
                    disabled={!online}
                    aria-label={t('notes.new')}
                    title={t('notes.new')}
                    className="rounded-full bg-accent p-2 text-accent-fg disabled:opacity-40"
                >
                    <Plus className="size-5" aria-hidden />
                </button>
            </div>

            {usedColors.length > 1 && (
                <div className="flex gap-2" role="group" aria-label={t('notes.filter')}>
                    {usedColors.map((color) => (
                        <button
                            key={color}
                            type="button"
                            onClick={() => setFilter(filter === color ? null : color)}
                            aria-pressed={filter === color}
                            aria-label={t(`notes.colors.${color}`)}
                            title={t(`notes.colors.${color}`)}
                            className={`size-7 rounded-full ${noteColorStyles[color].swatch} ${
                                filter === color ? 'ring-2 ring-fg ring-offset-2' : ''
                            }`}
                        />
                    ))}
                </div>
            )}

            {visible.length === 0 ? (
                <p className="text-muted">{t('notes.empty')}</p>
            ) : (
                <SortableNotes
                    notes={visible}
                    layout={layout}
                    // Sorting a filtered subset would be ambiguous, and offline it can't be saved.
                    sortable={filter === null && online}
                    onOpen={setEditing}
                    onReorder={(ids) => {
                        setNotes((current) => ids.map((id) => current.find((note) => note.id === id) as Note));
                        router.put(
                            `/${household.slug}/notes/order`,
                            { ids },
                            { preserveScroll: true, preserveState: true },
                        );
                    }}
                />
            )}

            <NoteEditor editing={editing} household={household} online={online} onClose={() => setEditing(null)} />
        </>
    );
}

/**
 * The grid of cards, sortable by drag & drop (dnd-kit).
 * Mouse: drag after moving 8px, so a click still opens the note.
 * Touch: press and hold for 250ms, so normal swiping still scrolls the page.
 * Keyboard: focus a card, Space to pick it up, arrow keys to move, Space to drop.
 */
function SortableNotes({
    notes,
    layout,
    sortable,
    onOpen,
    onReorder,
}: {
    notes: Note[];
    layout: Layout;
    sortable: boolean;
    onOpen: (note: Note) => void;
    onReorder: (ids: number[]) => void;
}) {
    const sensors = useSensors(
        useSensor(PointerSensor, { activationConstraint: { distance: 8 } }),
        useSensor(TouchSensor, { activationConstraint: { delay: 250, tolerance: 5 } }),
        useSensor(KeyboardSensor, {
            coordinateGetter: sortableKeyboardCoordinates,
            // Only Space picks up a card; Enter is left for opening it.
            keyboardCodes: { start: ['Space'], cancel: ['Escape'], end: ['Space'] },
        }),
    );
    // The browser still fires a click when a drag ends on the same card; ignore that one.
    const justDragged = useRef(false);

    function open(note: Note) {
        if (!justDragged.current) {
            onOpen(note);
        }
    }

    function handleDragEnd({ active, over }: DragEndEvent) {
        justDragged.current = true;
        setTimeout(() => (justDragged.current = false), 0);

        if (!over || active.id === over.id) {
            return;
        }

        const ids = notes.map((note) => note.id);
        const from = ids.indexOf(Number(active.id));
        const to = ids.indexOf(Number(over.id));
        onReorder(arrayMove(ids, from, to));
    }

    return (
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
            <SortableContext items={notes.map((note) => note.id)} strategy={rectSortingStrategy} disabled={!sortable}>
                {layout === 'columns' ? (
                    // Two independent columns, so every card keeps its own height. Notes alternate
                    // left/right, so reading row by row still follows their order.
                    <div className="grid grid-cols-2 items-start gap-3">
                        {[0, 1].map((column) => (
                            <ul key={column} className="flex flex-col gap-3">
                                {notes
                                    .filter((_, index) => index % 2 === column)
                                    .map((note) => (
                                        <NoteCard key={note.id} note={note} onOpen={() => open(note)} />
                                    ))}
                            </ul>
                        ))}
                    </div>
                ) : (
                    // Mosaic: small cells, each card spans as many as its content needs, and
                    // `dense` lets the browser fill gaps with later, smaller cards.
                    <ul className="grid grid-flow-dense auto-rows-[5rem] grid-cols-4 gap-3">
                        {notes.map((note) => (
                            <NoteCard
                                key={note.id}
                                note={note}
                                className={mosaicSize(note)}
                                onOpen={() => open(note)}
                            />
                        ))}
                    </ul>
                )}
            </SortableContext>
        </DndContext>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
