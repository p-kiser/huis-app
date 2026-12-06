import { useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { useTranslation } from 'react-i18next';

import { noteColorStyles } from '../../lib/noteColors';
import type { Note } from '../../lib/notes';
import NoteBody from '../NoteBody';

/** Grid area of a card in the mosaic, from its content. Classes written out for Tailwind. */
export function mosaicSize(note: Note): string {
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

export function NoteCard({ note, onOpen, className = '' }: { note: Note; onOpen: () => void; className?: string }) {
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
