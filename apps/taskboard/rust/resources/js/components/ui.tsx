import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { decodePaginationLabel } from '../lib/format';
import type { PaginationLink } from '../types';

interface PageHeaderProps {
    title: ReactNode;
    subtitle?: ReactNode;
    actions?: ReactNode;
}

export function PageHeader({ title, subtitle, actions }: PageHeaderProps) {
    return (
        <div className="mb-6 flex flex-wrap items-start justify-between gap-4">
            <div className="min-w-0">
                <h1 className="text-xl font-semibold text-zinc-900">{title}</h1>
                {subtitle && <div className="mt-1 text-sm text-zinc-500">{subtitle}</div>}
            </div>
            {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
        </div>
    );
}

interface CardProps {
    title?: ReactNode;
    actions?: ReactNode;
    className?: string;
    children: ReactNode;
}

export function Card({ title, actions, className = '', children }: CardProps) {
    return (
        <section className={`rounded-lg border border-zinc-200 bg-white p-4 shadow-xs ${className}`}>
            {(title || actions) && (
                <div className="mb-3 flex items-center justify-between gap-2">
                    {title && <h2 className="text-sm font-semibold text-zinc-800">{title}</h2>}
                    {actions}
                </div>
            )}
            {children}
        </section>
    );
}

export function EmptyState({ children }: { children: ReactNode }) {
    return <p className="py-4 text-center text-sm text-zinc-500">{children}</p>;
}

export function Table({ head, children }: { head: ReactNode[]; children: ReactNode }) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full text-left text-sm">
                <thead className="border-b border-zinc-200 text-xs text-zinc-500 uppercase">
                    <tr>
                        {head.map((cell, index) => (
                            <th key={index} className="px-2 py-2 font-medium">
                                {cell}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody className="divide-y divide-zinc-100">{children}</tbody>
            </table>
        </div>
    );
}

export function Td({
    children,
    className = '',
    colSpan,
}: {
    children?: ReactNode;
    className?: string;
    colSpan?: number;
}) {
    return (
        <td colSpan={colSpan} className={`px-2 py-2 align-top ${className}`}>
            {children}
        </td>
    );
}

export function Pagination({ links }: { links: PaginationLink[] }) {
    if (links.length <= 3) return null;

    return (
        <nav className="mt-4 flex flex-wrap gap-1" aria-label="Pagination">
            {links.map((link, index) => {
                const label = decodePaginationLabel(link.label);
                const base = 'rounded-md px-2.5 py-1 text-sm';
                if (link.url === null) {
                    return (
                        <span key={index} className={`${base} text-zinc-400`}>
                            {label}
                        </span>
                    );
                }
                return (
                    <Link
                        key={index}
                        href={link.url}
                        preserveScroll
                        className={`${base} ${link.active ? 'bg-zinc-900 text-white' : 'text-zinc-700 hover:bg-zinc-100'}`}
                    >
                        {label}
                    </Link>
                );
            })}
        </nav>
    );
}

export function SubNav({ items }: { items: { href: string; label: string; active?: boolean }[] }) {
    return (
        <nav className="mb-6 flex flex-wrap gap-1 border-b border-zinc-200">
            {items.map((item) => (
                <Link
                    key={item.href}
                    href={item.href}
                    className={`-mb-px border-b-2 px-3 py-2 text-sm ${
                        item.active
                            ? 'border-zinc-900 font-medium text-zinc-900'
                            : 'border-transparent text-zinc-500 hover:text-zinc-800'
                    }`}
                >
                    {item.label}
                </Link>
            ))}
        </nav>
    );
}

export function ProgressBar({ percent, label }: { percent: number; label?: string }) {
    const width = Math.min(100, Math.max(0, percent));
    return (
        <div
            role="progressbar"
            aria-label={label}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={width}
            className="h-2 w-full overflow-hidden rounded-full bg-zinc-100"
        >
            <div className="h-full rounded-full bg-emerald-500" style={{ width: `${width}%` }} />
        </div>
    );
}

export function ErrorBanner({ message }: { message?: string | null }) {
    if (!message) return null;
    return (
        <div role="alert" className="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-2 text-sm text-red-700">
            {message}
        </div>
    );
}
