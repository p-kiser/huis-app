import type { NoteColor } from './noteColors';

export interface Note {
    id: number;
    title: string;
    body: string;
    color: NoteColor;
}

/** The note being edited: an existing one, a new one, or none (editor closed). */
export type Editing = Note | 'new' | null;
