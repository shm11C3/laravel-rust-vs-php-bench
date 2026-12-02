import { router, usePage } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { LabelChip } from '../../components/badges';
import { Button, Field, TextInput } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { DurationTotal, LabelRef, Project, UserRef } from '../../types';

interface Props {
    project: Project;
    from: string;
    to: string;
    total: DurationTotal;
    by_user: (DurationTotal & { user: UserRef })[];
    by_label: (DurationTotal & { label: LabelRef | null })[];
    by_week: (DurationTotal & { week_start: string })[];
}

export default function TimeReportsShow({ project, from, to, total, by_user, by_label, by_week }: Props) {
    const { errors } = usePage().props;
    const [range, setRange] = useState({ from, to });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        router.get(`/projects/${project.id}/time-report`, range, { preserveState: true });
    };

    return (
        <AppLayout title={`Time report - ${project.name}`}>
            <ProjectNav project={project} current="time-report" />
            <PageHeader title="Time report" subtitle={`${from} to ${to}`} />

            <Card className="mb-6">
                <form onSubmit={submit} className="flex flex-wrap items-end gap-3">
                    <Field label="From" htmlFor="from" error={errors.from}>
                        <TextInput
                            id="from"
                            type="date"
                            required
                            value={range.from}
                            onChange={(event) => setRange({ ...range, from: event.target.value })}
                        />
                    </Field>
                    <Field label="To" htmlFor="to" error={errors.to}>
                        <TextInput
                            id="to"
                            type="date"
                            required
                            value={range.to}
                            onChange={(event) => setRange({ ...range, to: event.target.value })}
                        />
                    </Field>
                    <Button type="submit">Show</Button>
                    <div className="ml-auto text-right">
                        <p className="text-xs text-zinc-500">Total</p>
                        <p className="text-2xl font-semibold">{total.formatted}</p>
                    </div>
                </form>
            </Card>

            <div className="grid gap-6 lg:grid-cols-3">
                <Card title="By person">
                    <Breakdown
                        total={total.minutes}
                        rows={by_user.map(({ user, minutes, formatted }) => ({
                            key: user.id,
                            label: user.name,
                            minutes,
                            formatted,
                        }))}
                    />
                </Card>
                <Card title="By label">
                    <Breakdown
                        total={total.minutes}
                        rows={by_label.map(({ label, minutes, formatted }) => ({
                            key: label?.id ?? 'none',
                            label: label ? (
                                <LabelChip label={label} />
                            ) : (
                                <span className="text-zinc-500">No label</span>
                            ),
                            minutes,
                            formatted,
                        }))}
                    />
                </Card>
                <Card title="By week">
                    <Breakdown
                        total={Math.max(0, ...by_week.map((row) => row.minutes))}
                        rows={by_week.map(({ week_start, minutes, formatted }) => ({
                            key: week_start,
                            label: `Week of ${week_start}`,
                            minutes,
                            formatted,
                        }))}
                    />
                </Card>
            </div>
        </AppLayout>
    );
}

interface BreakdownRow extends DurationTotal {
    key: string | number;
    label: ReactNode;
}

function Breakdown({ rows, total }: { rows: BreakdownRow[]; total: number }) {
    if (rows.length === 0) return <EmptyState>No time logged in this period.</EmptyState>;

    return (
        <ul className="flex flex-col gap-2">
            {rows.map((row) => (
                <li key={row.key} className="text-sm">
                    <div className="flex items-center justify-between gap-2">
                        <span className="min-w-0 truncate">{row.label}</span>
                        <span className="font-mono text-xs text-zinc-600">{row.formatted}</span>
                    </div>
                    <div className="mt-1 h-1.5 rounded-full bg-zinc-100">
                        <div
                            className="h-1.5 rounded-full bg-zinc-700"
                            style={{ width: `${total > 0 ? (row.minutes / total) * 100 : 0}%` }}
                        />
                    </div>
                </li>
            ))}
        </ul>
    );
}
