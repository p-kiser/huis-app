/**
 * Small helpers for the Markdown toolbar. They edit the textarea's value directly
 * (it's an uncontrolled form field) and keep the selection where the user expects it.
 */

/** Wraps the selection in `marker`, e.g. **bold**. Without a selection, inserts **|** with the cursor inside. */
export function wrapSelection(textarea: HTMLTextAreaElement, marker: string): void {
    const { selectionStart: start, selectionEnd: end, value } = textarea;
    const selected = value.slice(start, end);

    textarea.setRangeText(`${marker}${selected}${marker}`, start, end, 'select');
    textarea.setSelectionRange(start + marker.length, end + marker.length);
    textarea.focus();
}

/** Puts `prefix` (e.g. "- ") in front of every selected line, or removes it if all lines have it. */
export function toggleLinePrefix(textarea: HTMLTextAreaElement, prefix: string): void {
    const { selectionStart, selectionEnd, value } = textarea;
    // Extend the selection to whole lines.
    const lineStart = value.lastIndexOf('\n', selectionStart - 1) + 1;
    const nextBreak = value.indexOf('\n', selectionEnd);
    const lineEnd = nextBreak === -1 ? value.length : nextBreak;

    const lines = value.slice(lineStart, lineEnd).split('\n');
    const allPrefixed = lines.every((line) => line.startsWith(prefix));
    const changed = lines.map((line) => (allPrefixed ? line.slice(prefix.length) : prefix + line)).join('\n');

    textarea.setRangeText(changed, lineStart, lineEnd, 'select');
    textarea.focus();
}

const LIST_ITEM = /^(\s*)([-*]|(\d+)\.)\s(.*)$/;

/**
 * Called on Enter. On a list line, the new line gets the same marker ("- ", or the next
 * number for "1. "). On an empty list item, the marker is removed instead, which ends
 * the list - like in Google Docs or Notion. Returns false (normal Enter) outside of lists.
 */
export function continueList(textarea: HTMLTextAreaElement): boolean {
    const { selectionStart, selectionEnd, value } = textarea;
    const lineStart = value.lastIndexOf('\n', selectionStart - 1) + 1;
    const match = LIST_ITEM.exec(value.slice(lineStart, selectionStart));

    if (!match) {
        return false;
    }

    const [, indent, marker, number, content] = match;

    if (content.trim() === '' && selectionStart === selectionEnd) {
        // Second Enter on an empty item: drop the marker and leave the list.
        textarea.setRangeText('', lineStart, selectionStart, 'end');
        return true;
    }

    const nextMarker = number ? `${Number(number) + 1}.` : marker;
    textarea.setRangeText(`\n${indent}${nextMarker} `, selectionStart, selectionEnd, 'end');
    return true;
}
