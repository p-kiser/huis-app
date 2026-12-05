import Markdown from 'react-markdown';
import remarkBreaks from 'remark-breaks';

/**
 * Renders a note's Markdown. Deliberately small: bold, italics, lists and paragraphs. Raw HTML is skipped (no script injection), and links are
 * shown as plain text because the whole card is a button.
 */
const allowedElements = ['p', 'br', 'strong', 'em', 'ul', 'ol', 'li', 'code'];

export default function NoteBody({ markdown }: { markdown: string }) {
    return (
        // dir="auto": a German note stays left-to-right in the Arabic UI, and vice versa.
        <div
            dir="auto"
            className="text-sm break-words [&_li]:my-0.5 [&_ol]:list-decimal [&_ol]:ps-5 [&_p]:my-1 [&_ul]:list-disc [&_ul]:ps-5"
        >
            <Markdown
                // A single line break stays a line break, like in a chat or the old jot.
                remarkPlugins={[remarkBreaks]}
                allowedElements={allowedElements}
                unwrapDisallowed
                skipHtml
            >
                {markdown}
            </Markdown>
        </div>
    );
}
