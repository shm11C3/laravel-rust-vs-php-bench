import { usePage } from '@inertiajs/react';

import type { SharedProps } from '../types';

export function useShared(): SharedProps {
    return usePage<SharedProps>().props;
}

export function useTimezone(): string {
    return useShared().auth.user?.timezone ?? 'UTC';
}

/** Reads `flash.success` from the page's flash field or, as some backends send it, from shared props. */
export function useFlashSuccess(): string | null {
    const page = usePage<SharedProps>();
    const fromFlash = page.flash?.success;
    if (typeof fromFlash === 'string' && fromFlash !== '') return fromFlash;
    const fromProps = page.props.flash?.success;
    return typeof fromProps === 'string' && fromProps !== '' ? fromProps : null;
}

/** Field errors are strings by default; some backends send arrays, so take the first message. */
export function firstError(error: unknown): string | undefined {
    if (typeof error === 'string') return error;
    if (Array.isArray(error) && typeof error[0] === 'string') return error[0];
    return undefined;
}
