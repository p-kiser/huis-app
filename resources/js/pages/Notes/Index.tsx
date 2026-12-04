import { Form, router, usePage } from '@inertiajs/react';
import { Bold, Italic, List, ListOrdered, Plus } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode, RefObject } from 'react';

import NoteBody from '../../components/NoteBody';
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

/** The note being edited: an existing one, a new one, or none (editor closed). */
type Editing = Note | 'new' | null;

export default function Index({ notes }: { notes: Note[] }) {
    const household = usePage<SharedProps>().props.household as HouseholdLink;
    const online = useOnline();
    const [editing, setEditing] = useState<Editing>(null);
    const [filter, setFilter] = useState<NoteColor | null>(null);

    // Only offer filters for colors that are actually used.
    const usedColors = noteColors.filter((color) => notes.some((note) => note.color === color));
    const visible = filter ? notes.filter((note) => note.color === filter) : notes;

    return (
        <>
            <div className="flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Notizen</h1>
                <button
                    type="button"
                    onClick={() => setEditing('new')}
                    disabled={!online}
                    aria-label="Neue Notiz"
                    title="Neue Notiz"
                    className="rounded-full bg-zinc-900 p-2 text-white disabled:opacity-40"
                >
                    <Plus className="size-5" aria-hidden />
                </button>
            </div>

            {usedColors.length > 1 && (
                <div className="flex gap-2" role="group" aria-label="Nach Farbe filtern">
                    {usedColors.map((color) => (
                        <button
                            key={color}
                            type="button"
                            onClick={() => setFilter(filter === color ? null : color)}
                            aria-pressed={filter === color}
                            aria-label={noteColorStyles[color].label}
                            title={noteColorStyles[color].label}
                            className={`size-7 rounded-full ${noteColorStyles[color].swatch} ${
                                filter === color ? 'ring-2 ring-zinc-900 ring-offset-2' : ''
                            }`}
                        />
                    ))}
                </div>
            )}

            {visible.length === 0 ? (
                <p className="text-zinc-500">Noch keine Notizen.</p>
            ) : (
                <ul className="grid grid-cols-2 gap-3">
                    {visible.map((note) => (
                        <li key={note.id}>
                            <button
                                type="button"
                                onClick={() => setEditing(note)}
                                className={`flex h-full w-full flex-col gap-1 rounded-lg border p-3 text-left shadow-sm ${noteColorStyles[note.color].card}`}
                            >
                                {note.title && <span className="font-semibold break-words">{note.title}</span>}
                                {/* Long notes are cut off; the editor shows everything. */}
                                <div className="max-h-48 overflow-hidden">
                                    <NoteBody markdown={note.body} />
                                </div>
                            </button>
                        </li>
                    ))}
                </ul>
            )}

            <NoteEditor editing={editing} household={household} online={online} onClose={() => setEditing(null)} />
        </>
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
            aria-label={note ? 'Notiz bearbeiten' : 'Neue Notiz'}
            className="m-auto w-[min(28rem,calc(100%-2rem))] rounded-lg p-0 shadow-xl backdrop:bg-black/40"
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
                                placeholder="Titel"
                                maxLength={200}
                                aria-label="Titel"
                                className="rounded border border-zinc-300 px-3 py-2 font-semibold"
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
                                placeholder="Notiz (**fett**, *kursiv*, - Liste)"
                                rows={8}
                                maxLength={10000}
                                aria-label="Notiz"
                                className="rounded border border-zinc-300 px-3 py-2"
                            />
                            {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                            {errors.body && <p className="text-sm text-red-600">{errors.body}</p>}

                            <div className="flex gap-2" role="radiogroup" aria-label="Farbe">
                                {noteColors.map((color) => (
                                    <label key={color} title={noteColorStyles[color].label}>
                                        <input
                                            type="radio"
                                            name="color"
                                            value={color}
                                            defaultChecked={(note?.color ?? 'yellow') === color}
                                            className="peer sr-only"
                                        />
                                        <span
                                            className={`block size-8 cursor-pointer rounded-full ${noteColorStyles[color].swatch} peer-checked:ring-2 peer-checked:ring-zinc-900 peer-checked:ring-offset-2 peer-focus-visible:outline-2`}
                                        />
                                        <span className="sr-only">{noteColorStyles[color].label}</span>
                                    </label>
                                ))}
                            </div>

                            {confirmDelete ? (
                                <div className="flex items-center justify-between gap-2 rounded bg-red-50 p-3">
                                    <span className="text-sm text-red-900">Notiz wirklich löschen?</span>
                                    <div className="flex gap-2">
                                        <button
                                            type="button"
                                            onClick={() => setConfirmDelete(false)}
                                            className="rounded px-3 py-1 text-sm hover:bg-red-100"
                                        >
                                            Nein
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => router.delete(action, { onSuccess: onClose })}
                                            className="rounded bg-red-600 px-3 py-1 text-sm text-white"
                                        >
                                            Löschen
                                        </button>
                                    </div>
                                </div>
                            ) : (
                                <div className="flex items-center justify-between gap-2">
                                    {note ? (
                                        <button
                                            type="button"
                                            onClick={() => setConfirmDelete(true)}
                                            className="rounded px-3 py-2 text-sm text-red-600 hover:bg-red-50"
                                        >
                                            Löschen
                                        </button>
                                    ) : (
                                        <span />
                                    )}
                                    <div className="flex gap-2">
                                        <button
                                            type="button"
                                            onClick={onClose}
                                            className="rounded px-3 py-2 text-sm hover:bg-zinc-100"
                                        >
                                            Abbrechen
                                        </button>
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                                        >
                                            Speichern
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
    const buttons = [
        { label: 'Fett', icon: Bold, run: (el: HTMLTextAreaElement) => wrapSelection(el, '**') },
        { label: 'Kursiv', icon: Italic, run: (el: HTMLTextAreaElement) => wrapSelection(el, '*') },
        { label: 'Aufzählung', icon: List, run: (el: HTMLTextAreaElement) => toggleLinePrefix(el, '- ') },
        {
            label: 'Nummerierte Liste',
            icon: ListOrdered,
            run: (el: HTMLTextAreaElement) => toggleLinePrefix(el, '1. '),
        },
    ];

    return (
        <div className="flex gap-1" role="toolbar" aria-label="Formatierung">
            {buttons.map(({ label, icon: Icon, run }) => (
                <button
                    key={label}
                    type="button"
                    aria-label={label}
                    title={label}
                    // Keep the textarea's selection: a mousedown on the button would move the focus.
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => textarea.current && run(textarea.current)}
                    className="rounded p-2 text-zinc-600 hover:bg-zinc-100"
                >
                    <Icon className="size-4" aria-hidden />
                </button>
            ))}
        </div>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
