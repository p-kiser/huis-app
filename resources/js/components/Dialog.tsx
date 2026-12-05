import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

/** A native modal dialog (Esc and backdrop handling for free), open while `open` is true. */
export function Dialog({
    open,
    label,
    onClose,
    children,
}: {
    open: boolean;
    label: string;
    onClose: () => void;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        if (open) {
            dialog.current?.showModal();
        } else {
            dialog.current?.close();
        }
    }, [open]);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-label={label}
            className="m-auto w-[min(28rem,calc(100%-2rem))] rounded-lg bg-surface-solid p-0 text-fg shadow-xl backdrop:bg-black/40"
        >
            {open && children}
        </dialog>
    );
}

/** Delete (with confirmation) on the left, cancel and save on the right. */
export function FormFooter({
    deleteAction,
    confirmText,
    processing,
    onClose,
}: {
    /** URL to DELETE; no delete button without it. */
    deleteAction: string | null;
    confirmText: string;
    processing: boolean;
    onClose: () => void;
}) {
    const [confirmDelete, setConfirmDelete] = useState(false);
    const { t } = useTranslation();

    if (confirmDelete && deleteAction) {
        return (
            <div className="flex items-center justify-between gap-2 rounded bg-danger-surface p-3">
                <span className="text-sm text-danger">{confirmText}</span>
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
                        onClick={() => router.delete(deleteAction, { onSuccess: onClose })}
                        className="rounded bg-danger px-3 py-1 text-sm text-white"
                    >
                        {t('actions.delete')}
                    </button>
                </div>
            </div>
        );
    }

    return (
        <div className="flex items-center justify-between gap-2">
            {deleteAction ? (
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
                <button type="button" onClick={onClose} className="rounded px-3 py-2 text-sm hover:bg-surface-muted">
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
    );
}

export const fieldClass = 'rounded border border-border bg-surface-solid px-3 py-2';
export const labelClass = 'flex flex-col gap-1 text-sm';
