import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { useFlashSuccess } from '../lib/shared';

export default function GuestLayout({ title, children }: { title: string; children: ReactNode }) {
    const flash = useFlashSuccess();

    return (
        <>
            <Head title={`${title} - Taskboard`} />
            <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4 text-zinc-900">
                <main className="w-full max-w-sm">
                    <p className="mb-6 text-center text-lg font-semibold">Taskboard</p>
                    {flash && (
                        <div
                            role="status"
                            className="mb-4 rounded-md border border-emerald-200 bg-emerald-50 px-4 py-2 text-sm text-emerald-800"
                        >
                            {flash}
                        </div>
                    )}
                    <div className="rounded-lg border border-zinc-200 bg-white p-6 shadow-xs">
                        <h1 className="mb-4 text-lg font-semibold">{title}</h1>
                        {children}
                    </div>
                </main>
            </div>
        </>
    );
}
