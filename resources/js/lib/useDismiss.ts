import { useEffect, useRef } from 'react';

/**
 * Makes a <details> dropdown close like a menu: on a click or tap outside of it, and on
 * Escape (focus goes back to its <summary>, so keyboard users don't lose their place).
 * <details> itself only toggles on its own summary.
 */
export function useDismiss<T extends HTMLDetailsElement = HTMLDetailsElement>() {
    const ref = useRef<T>(null);

    useEffect(() => {
        function close(focusSummary: boolean) {
            const details = ref.current;
            if (!details?.open) {
                return;
            }
            details.open = false;
            if (focusSummary) {
                details.querySelector('summary')?.focus();
            }
        }

        function onPointerDown(event: PointerEvent) {
            if (!ref.current?.contains(event.target as Node)) {
                close(false);
            }
        }

        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                close(true);
            }
        }

        document.addEventListener('pointerdown', onPointerDown);
        document.addEventListener('keydown', onKeyDown);

        return () => {
            document.removeEventListener('pointerdown', onPointerDown);
            document.removeEventListener('keydown', onKeyDown);
        };
    }, []);

    return ref;
}
