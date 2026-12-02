import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { useFlashSuccess, useShared } from '../lib/shared';

interface Props {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: Props) {
    const { auth, unread_notifications } = useShared();
    const flash = useFlashSuccess();
    const url = usePage().url;

    const navLink = (href: string, label: ReactNode) => (
        <Link
            href={href}
            className={`rounded-md px-3 py-1.5 text-sm ${
                url.startsWith(href) ? 'bg-zinc-100 font-medium text-zinc-900' : 'text-zinc-600 hover:text-zinc-900'
            }`}
        >
            {label}
        </Link>
    );

    return (
        <>
            <Head title={`${title} - Taskboard`} />
            <div className="min-h-screen bg-zinc-50 text-zinc-900">
                <header className="border-b border-zinc-200 bg-white">
                    <div className="mx-auto flex max-w-7xl flex-wrap items-center gap-2 px-4 py-2">
                        <Link href="/dashboard" className="mr-4 text-base font-semibold">
                            Taskboard
                        </Link>
                        <nav className="flex flex-wrap items-center gap-1">
                            {navLink('/dashboard', 'Dashboard')}
                            {navLink('/organizations', 'Organizations')}
                            {navLink(
                                '/notifications',
                                <span className="inline-flex items-center gap-1.5">
                                    Notifications
                                    {unread_notifications > 0 && (
                                        <span className="rounded-full bg-red-600 px-1.5 text-xs font-semibold text-white">
                                            {unread_notifications}
                                        </span>
                                    )}
                                </span>,
                            )}
                        </nav>
                        <div className="ml-auto flex items-center gap-3">
                            {auth.user && <span className="text-sm text-zinc-600">{auth.user.name}</span>}
                            {navLink('/profile', 'Profile')}
                            {navLink('/settings/tokens', 'API tokens')}
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="rounded-md px-3 py-1.5 text-sm text-zinc-600 hover:bg-zinc-100 hover:text-zinc-900"
                            >
                                Log out
                            </Link>
                        </div>
                    </div>
                </header>
                {auth.user?.email_verified_at === null && <VerifyEmailBanner />}
                <main className="mx-auto max-w-7xl px-4 py-6">
                    {flash && (
                        <div
                            role="status"
                            className="mb-4 rounded-md border border-emerald-200 bg-emerald-50 px-4 py-2 text-sm text-emerald-800"
                        >
                            {flash}
                        </div>
                    )}
                    {children}
                </main>
            </div>
        </>
    );
}

function VerifyEmailBanner() {
    const [sending, setSending] = useState(false);

    const resend = () => {
        router.post(
            '/email/verification-notification',
            {},
            { preserveScroll: true, onStart: () => setSending(true), onFinish: () => setSending(false) },
        );
    };

    return (
        <div className="border-b border-amber-200 bg-amber-50">
            <div className="mx-auto flex max-w-7xl flex-wrap items-center gap-3 px-4 py-2 text-sm text-amber-900">
                <span>Your email address is not verified. Check your inbox for the verification link.</span>
                <button
                    type="button"
                    onClick={resend}
                    disabled={sending}
                    className="rounded-md border border-amber-300 bg-white px-2 py-1 text-xs font-medium text-amber-900 hover:bg-amber-100 disabled:opacity-50"
                >
                    Resend verification email
                </button>
            </div>
        </div>
    );
}
