import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Button } from './Button';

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
                    <Button variant="ghost" size="sm" onClick={() => setConfirmDelete(false)}>
                        {t('actions.no')}
                    </Button>
                    <Button
                        variant="dangerSolid"
                        size="sm"
                        onClick={() => router.delete(deleteAction, { onSuccess: onClose })}
                    >
                        {t('actions.delete')}
                    </Button>
                </div>
            </div>
        );
    }

    return (
        <div className="flex items-center justify-between gap-2">
            {deleteAction ? (
                <Button variant="danger" onClick={() => setConfirmDelete(true)}>
                    {t('actions.delete')}
                </Button>
            ) : (
                <span />
            )}
            <div className="flex gap-2">
                <Button variant="ghost" onClick={onClose}>
                    {t('actions.cancel')}
                </Button>
                <Button type="submit" disabled={processing}>
                    {t('actions.save')}
                </Button>
            </div>
        </div>
    );
}

export const fieldClass = 'rounded border border-border bg-surface-solid px-3 py-2';
export const labelClass = 'flex flex-col gap-1 text-sm';
