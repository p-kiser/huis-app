import type { ButtonHTMLAttributes } from 'react';

/** The app's buttons; one place for their look. */
const variants = {
    /** The main action (save, add): filled with the accent. */
    primary: 'bg-accent font-medium text-accent-fg disabled:opacity-50',
    /** Secondary actions (cancel): text only. */
    ghost: 'hover:bg-surface-muted disabled:opacity-50',
    /** Next to content (settle up, recurring): outlined. */
    outline: 'border border-border hover:bg-surface-muted disabled:opacity-50',
    /** Starts a delete: red text. */
    danger: 'text-danger hover:bg-danger-surface disabled:opacity-50',
    /** Confirms a delete: filled red. */
    dangerSolid: 'bg-danger text-white disabled:opacity-50',
} as const;

const sizes = {
    md: 'px-4 py-2 text-sm',
    sm: 'px-3 py-1 text-sm',
} as const;

export type ButtonVariant = keyof typeof variants;

/** The classes of a button, for links and other elements that should look like one. */
export function buttonClass(variant: ButtonVariant, size: keyof typeof sizes = 'md'): string {
    return `inline-flex items-center justify-center gap-1 rounded ${sizes[size]} ${variants[variant]}`;
}

export function Button({
    variant = 'primary',
    size = 'md',
    type = 'button',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: ButtonVariant; size?: keyof typeof sizes }) {
    return <button type={type} className={`${buttonClass(variant, size)} ${className}`} {...props} />;
}
