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
import {
    SortableContext,
    arrayMove,
    rectSortingStrategy,
    sortableKeyboardCoordinates,
    useSortable,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Form, router, usePage } from '@inertiajs/react';
import { Bold, Columns2, Italic, LayoutDashboard, List, ListOrdered, Plus } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode, RefObject } from 'react';
import { useTranslation } from 'react-i18next';

import NoteBody from '../../components/NoteBody';
import { useServerMessage } from '../../i18n/serverMessages';
import AppLayout from '../../layouts/AppLayout';
import { continueList, toggleLinePrefix, wrapSelection } from '../../lib/markdownEditing';
import { noteColorStyles, noteColors } from '../../lib/noteColors';
import type { NoteColor } from '../../lib/noteColors';
import { useOnline } from '../../lib/offline';
import type { HouseholdLink, SharedProps } from '../../types';

interface Note {
    id: number;
    title: string;
    body: string;
    color: NoteColor;
}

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

/** The note being edited: an existing one, a new one, or none (editor closed). */
type Editing = Note | 'new' | null;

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

/** Grid area of a card in the mosaic, from its content. Classes written out for Tailwind. */
function mosaicSize(note: Note): string {
    const length = note.title.length + note.body.length;
    const lines = note.body.split('\n').length;

    if (length > 300 || lines > 8) {
        return 'col-span-4 row-span-3';
    }
    if (length > 120 || lines > 4) {
        return 'col-span-2 row-span-3';
    }
    if (length > 40 || lines > 2) {
        return 'col-span-2 row-span-2';
    }
    if (length > 15) {
        return 'col-span-2 row-span-1';
    }
    return 'col-span-1 row-span-1';
}

function NoteCard({ note, onOpen, className = '' }: { note: Note; onOpen: () => void; className?: string }) {
    const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: note.id });
    const { t } = useTranslation();

    return (
        <li
            ref={setNodeRef}
            // Translate only: CSS.Transform would also scale the card to the size of the
            // card it is about to replace, which squeezes the text while dragging.
            style={{ transform: CSS.Translate.toString(transform), transition }}
            className={`${className} ${isDragging ? 'relative z-10' : ''}`}
        >
            {/* A div with role="button": a real <button> may not contain paragraphs and lists. */}
            <div
                {...attributes}
                {...listeners}
                role="button"
                tabIndex={0}
                aria-label={note.title || t('notes.note')}
                onClick={onOpen}
                onKeyDown={(event) => {
                    // Space belongs to dnd-kit (pick up / drop); Enter opens the note.
                    if (event.key === 'Enter') {
                        onOpen();
                    }
                    listeners?.onKeyDown?.(event);
                }}
                className={`flex h-full cursor-pointer flex-col gap-1 overflow-hidden rounded-lg border p-3 text-start shadow-sm select-none [-webkit-touch-callout:none] ${
                    noteColorStyles[note.color].card
                } ${isDragging ? 'shadow-lg ring-2 ring-fg/20' : ''}`}
            >
                {note.title && <span className="font-semibold break-words">{note.title}</span>}
                {/* Long notes are cut off; the editor shows everything. */}
                <div className="max-h-48 min-h-0 overflow-hidden">
                    <NoteBody markdown={note.body} />
                </div>
            </div>
        </li>
    );
}

/** Create or edit a note in a native modal dialog (Esc and backdrop handling for free). */
function NoteEditor({
    editing,
    household,
    online,
    onClose,
}: {
    editing: Editing;
    household: HouseholdLink;
    online: boolean;
    onClose: () => void;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const body = useRef<HTMLTextAreaElement>(null);
    const [confirmDelete, setConfirmDelete] = useState(false);
    const { t } = useTranslation();
    const serverMessage = useServerMessage();
    const note = editing === 'new' ? null : editing;

    useEffect(() => {
        if (editing) {
            setConfirmDelete(false);
            dialog.current?.showModal();
        } else {
            dialog.current?.close();
        }
    }, [editing]);

    const action = note ? `/${household.slug}/notes/${note.id}` : `/${household.slug}/notes`;

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-label={note ? t('notes.edit') : t('notes.new')}
            className="m-auto w-[min(28rem,calc(100%-2rem))] rounded-lg bg-surface-solid p-0 text-fg shadow-xl backdrop:bg-black/40"
        >
            {editing && (
                <Form
                    // A fresh form per note, so the fields start with that note's values.
                    key={note?.id ?? 'new'}
                    action={action}
                    method={note ? 'put' : 'post'}
                    onSuccess={onClose}
                    disableWhileProcessing
                    className="flex flex-col gap-3 p-4"
                >
                    {({ errors, processing }) => (
                        <fieldset disabled={!online} className="flex flex-col gap-3 disabled:opacity-50">
                            <input
                                type="text"
                                name="title"
                                defaultValue={note?.title ?? ''}
                                placeholder={t('notes.noteTitle')}
                                dir="auto"
                                maxLength={200}
                                aria-label={t('notes.noteTitle')}
                                className="rounded border border-border px-3 py-2 font-semibold"
                            />
                            <MarkdownToolbar textarea={body} />
                            <textarea
                                ref={body}
                                onKeyDown={(event) => {
                                    // Cmd/Ctrl+B and +I, as in any text editor.
                                    if ((event.metaKey || event.ctrlKey) && (event.key === 'b' || event.key === 'i')) {
                                        event.preventDefault();
                                        wrapSelection(event.currentTarget, event.key === 'b' ? '**' : '*');
                                    }

                                    // Enter continues a list. Shift+Enter is a plain line break, and
                                    // isComposing skips the Enter that confirms an IME/autocorrect word.
                                    if (
                                        event.key === 'Enter' &&
                                        !event.shiftKey &&
                                        !event.nativeEvent.isComposing &&
                                        continueList(event.currentTarget)
                                    ) {
                                        event.preventDefault();
                                    }
                                }}
                                name="body"
                                defaultValue={note?.body ?? ''}
                                placeholder={t('notes.bodyPlaceholder')}
                                dir="auto"
                                rows={8}
                                maxLength={10000}
                                aria-label={t('notes.note')}
                                className="rounded border border-border px-3 py-2"
                            />
                            {errors.title && <p className="text-sm text-danger">{serverMessage(errors.title)}</p>}
                            {errors.body && <p className="text-sm text-danger">{serverMessage(errors.body)}</p>}
                            {errors.color && <p className="text-sm text-danger">{serverMessage(errors.color)}</p>}

                            <div className="flex gap-2" role="radiogroup" aria-label={t('notes.color')}>
                                {noteColors.map((color) => (
                                    <label key={color} title={t(`notes.colors.${color}`)}>
                                        <input
                                            type="radio"
                                            name="color"
                                            value={color}
                                            defaultChecked={(note?.color ?? 'yellow') === color}
                                            className="peer sr-only"
                                        />
                                        <span
                                            className={`block size-8 cursor-pointer rounded-full ${noteColorStyles[color].swatch} peer-checked:ring-2 peer-checked:ring-fg peer-checked:ring-offset-2 peer-focus-visible:outline-2`}
                                        />
                                        <span className="sr-only">{t(`notes.colors.${color}`)}</span>
                                    </label>
                                ))}
                            </div>

                            {confirmDelete ? (
                                <div className="flex items-center justify-between gap-2 rounded bg-danger-surface p-3">
                                    <span className="text-sm text-danger">{t('notes.confirmDelete')}</span>
                                    <div className="flex gap-2">
                                        <button
                                            type="button"
                                            onClick={() => setConfirmDelete(false)}
                                            className="rounded px-3 py-1 text-sm hover:bg-danger-surface"
                                        >
                                            {t('actions.no')}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => router.delete(action, { onSuccess: onClose })}
                                            className="rounded bg-danger px-3 py-1 text-sm text-white"
                                        >
                                            {t('actions.delete')}
                                        </button>
                                    </div>
                                </div>
                            ) : (
                                <div className="flex items-center justify-between gap-2">
                                    {note ? (
                                        <button
                                            type="button"
                                            onClick={() => setConfirmDelete(true)}
                                            className="rounded px-3 py-2 text-sm text-danger hover:bg-danger-surface"
                                        >
                                            {t('actions.delete')}
                                        </button>
                                    ) : (
                                        <span />
                                    )}
                                    <div className="flex gap-2">
                                        <button
                                            type="button"
                                            onClick={onClose}
                                            className="rounded px-3 py-2 text-sm hover:bg-surface-muted"
                                        >
                                            {t('actions.cancel')}
                                        </button>
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded bg-accent px-4 py-2 text-sm font-medium text-accent-fg disabled:opacity-50"
                                        >
                                            {t('actions.save')}
                                        </button>
                                    </div>
                                </div>
                            )}
                        </fieldset>
                    )}
                </Form>
            )}
        </dialog>
    );
}

/** Buttons that insert Markdown into the note's text. */
function MarkdownToolbar({ textarea }: { textarea: RefObject<HTMLTextAreaElement | null> }) {
    const { t } = useTranslation();
    const buttons = [
        { label: t('notes.bold'), icon: Bold, run: (el: HTMLTextAreaElement) => wrapSelection(el, '**') },
        { label: t('notes.italic'), icon: Italic, run: (el: HTMLTextAreaElement) => wrapSelection(el, '*') },
        { label: t('notes.bulletList'), icon: List, run: (el: HTMLTextAreaElement) => toggleLinePrefix(el, '- ') },
        {
            label: t('notes.numberedList'),
            icon: ListOrdered,
            run: (el: HTMLTextAreaElement) => toggleLinePrefix(el, '1. '),
        },
    ];

    return (
        <div className="flex gap-1" role="toolbar" aria-label={t('notes.formatting')}>
            {buttons.map(({ label, icon: Icon, run }) => (
                <button
                    key={label}
                    type="button"
                    aria-label={label}
                    title={label}
                    // Keep the textarea's selection: a mousedown on the button would move the focus.
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => textarea.current && run(textarea.current)}
                    className="rounded p-2 text-muted hover:bg-surface-muted"
                >
                    <Icon className="size-4" aria-hidden />
                </button>
            ))}
        </div>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
