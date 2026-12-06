import { Form } from '@inertiajs/react';
import { Bold, Italic, List, ListOrdered } from 'lucide-react';
import { useRef } from 'react';
import type { RefObject } from 'react';
import { useTranslation } from 'react-i18next';

import { continueList, toggleLinePrefix, wrapSelection } from '../../lib/markdownEditing';
import { noteColorStyles, noteColors } from '../../lib/noteColors';
import type { Editing } from '../../lib/notes';
import type { HouseholdLink } from '../../types';
import { Dialog, FormFooter } from '../Dialog';
import { FieldError } from '../FieldError';

/** Create or edit a note. */
export function NoteEditor({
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
    const body = useRef<HTMLTextAreaElement>(null);
    const { t } = useTranslation();
    const note = editing === 'new' ? null : editing;
    const action = note ? `/${household.slug}/notes/${note.id}` : `/${household.slug}/notes`;

    return (
        <Dialog open={editing !== null} label={note ? t('notes.edit') : t('notes.new')} onClose={onClose}>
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
                        <FieldError message={errors.title} />
                        <FieldError message={errors.body} />
                        <FieldError message={errors.color} />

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

                        <FormFooter
                            deleteAction={note ? action : null}
                            confirmText={t('notes.confirmDelete')}
                            processing={processing}
                            onClose={onClose}
                        />
                    </fieldset>
                )}
            </Form>
        </Dialog>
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
