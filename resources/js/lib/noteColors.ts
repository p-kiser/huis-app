/** Note colors as stored in the database (NoteColor in src/models/note.rs). */
export const noteColors = ['yellow', 'pink', 'green', 'blue', 'purple', 'gray'] as const;

export type NoteColor = (typeof noteColors)[number];

/**
 * How each color looks. The classes are written out in full so Tailwind finds them;
 * the styling overhaul (themes) only has to change this map.
 */
export const noteColorStyles: Record<NoteColor, { card: string; swatch: string; label: string }> = {
    yellow: { card: 'bg-yellow-100 border-yellow-300', swatch: 'bg-yellow-300', label: 'Gelb' },
    pink: { card: 'bg-pink-100 border-pink-300', swatch: 'bg-pink-300', label: 'Rosa' },
    green: { card: 'bg-green-100 border-green-300', swatch: 'bg-green-300', label: 'Grün' },
    blue: { card: 'bg-sky-100 border-sky-300', swatch: 'bg-sky-300', label: 'Blau' },
    purple: { card: 'bg-violet-100 border-violet-300', swatch: 'bg-violet-300', label: 'Violett' },
    gray: { card: 'bg-zinc-100 border-zinc-300', swatch: 'bg-zinc-300', label: 'Grau' },
};
