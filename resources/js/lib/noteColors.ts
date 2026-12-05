/** Note colors as stored in the database (NoteColor in src/models/note.rs). */
export const noteColors = ['yellow', 'pink', 'green', 'blue', 'purple', 'gray'] as const;

export type NoteColor = (typeof noteColors)[number];

/**
 * How each color looks; the names are translated (notes.colors.*). The classes are written out in full so Tailwind finds them;
 * the styling overhaul (themes) only has to change this map. Cards keep dark text
 * in every theme, because their background is always a light pastel.
 */
export const noteColorStyles: Record<NoteColor, { card: string; swatch: string }> = {
    yellow: { card: 'bg-yellow-100 border-yellow-300 text-zinc-900', swatch: 'bg-yellow-300' },
    pink: { card: 'bg-pink-100 border-pink-300 text-zinc-900', swatch: 'bg-pink-300' },
    green: { card: 'bg-green-100 border-green-300 text-zinc-900', swatch: 'bg-green-300' },
    blue: { card: 'bg-sky-100 border-sky-300 text-zinc-900', swatch: 'bg-sky-300' },
    purple: { card: 'bg-violet-100 border-violet-300 text-zinc-900', swatch: 'bg-violet-300' },
    gray: { card: 'bg-zinc-100 border-zinc-300 text-zinc-900', swatch: 'bg-zinc-300' },
};
