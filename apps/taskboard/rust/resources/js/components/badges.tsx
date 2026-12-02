import type { ReactNode } from 'react';

import { humanize } from '../lib/format';
import type { LabelRef, Priority, Role } from '../types';

const tones = {
    gray: 'bg-zinc-100 text-zinc-700',
    blue: 'bg-sky-100 text-sky-800',
    green: 'bg-emerald-100 text-emerald-800',
    amber: 'bg-amber-100 text-amber-800',
    orange: 'bg-orange-100 text-orange-800',
    red: 'bg-red-100 text-red-800',
    violet: 'bg-violet-100 text-violet-800',
};

export type Tone = keyof typeof tones;

export function Badge({ tone = 'gray', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span className={`inline-flex items-center rounded px-1.5 py-0.5 text-xs font-medium ${tones[tone]}`}>
            {children}
        </span>
    );
}

const priorityTones: Record<Priority, Tone> = {
    none: 'gray',
    low: 'blue',
    medium: 'amber',
    high: 'orange',
    urgent: 'red',
};

export function PriorityBadge({ priority }: { priority: Priority }) {
    if (priority === 'none') return null;
    return <Badge tone={priorityTones[priority]}>{humanize(priority)}</Badge>;
}

const roleTones: Record<Role, Tone> = {
    owner: 'violet',
    admin: 'blue',
    member: 'green',
    guest: 'gray',
};

export function RoleBadge({ role }: { role: Role }) {
    return <Badge tone={roleTones[role]}>{humanize(role)}</Badge>;
}

export function LabelChip({ label }: { label: LabelRef }) {
    return (
        <span className="inline-flex items-center gap-1 rounded-full border border-zinc-200 bg-white px-2 py-0.5 text-xs text-zinc-700">
            <span className="size-2 rounded-full" style={{ backgroundColor: label.color }} />
            {label.name}
        </span>
    );
}

export function Labels({ labels }: { labels: LabelRef[] }) {
    if (labels.length === 0) return null;
    return (
        <span className="inline-flex flex-wrap gap-1">
            {labels.map((label) => (
                <LabelChip key={label.id} label={label} />
            ))}
        </span>
    );
}
