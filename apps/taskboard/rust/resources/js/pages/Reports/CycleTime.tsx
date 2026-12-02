import { router, usePage } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Button, Field, Select, TextInput } from '../../components/form';
import { OrganizationNav, ReportNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatHours } from '../../lib/format';
import type { CycleTimeStats, OrganizationRef, ProjectSummaryRef } from '../../types';

type Week = CycleTimeStats & { week_start: string };
type Metric = 'average_hours' | 'median_hours';

interface Props {
    organization: OrganizationRef;
    from: string;
    to: string;
    project_id: number | null;
    weeks: Week[];
    overall: CycleTimeStats;
    projects: ProjectSummaryRef[];
}

const metrics: [Metric, string][] = [
    ['average_hours', 'Average'],
    ['median_hours', 'Median'],
];

export default function ReportsCycleTime(props: Props) {
    const { organization, from, to, project_id, weeks, overall, projects } = props;
    const { errors } = usePage().props;
    const [filters, setFilters] = useState({ from, to, project_id: project_id === null ? '' : String(project_id) });
    const [metric, setMetric] = useState<Metric>('median_hours');

    const submit = (event: FormEvent) => {
        event.preventDefault();
        const query: Record<string, string> = { from: filters.from, to: filters.to };
        if (filters.project_id !== '') query.project_id = filters.project_id;
        router.get(`/organizations/${organization.id}/reports/cycle-time`, query, { preserveState: true });
    };

    return (
        <AppLayout title={`Cycle time - ${organization.name}`}>
            <OrganizationNav organization={organization} current="reports" />
            <ReportNav organizationId={organization.id} current="cycle-time" />
            <PageHeader
                title="Cycle time"
                subtitle={`Hours from creation to completion for tasks completed ${from} to ${to}. Weeks start on Monday (UTC).`}
            />

            <Card className="mb-6">
                <form onSubmit={submit} className="flex flex-wrap items-end gap-3">
                    <Field label="From" htmlFor="from" error={errors.from}>
                        <TextInput
                            id="from"
                            type="date"
                            required
                            value={filters.from}
                            onChange={(event) => setFilters({ ...filters, from: event.target.value })}
                        />
                    </Field>
                    <Field label="To" htmlFor="to" error={errors.to}>
                        <TextInput
                            id="to"
                            type="date"
                            required
                            value={filters.to}
                            onChange={(event) => setFilters({ ...filters, to: event.target.value })}
                        />
                    </Field>
                    <Field label="Project" htmlFor="project_id" error={errors.project_id}>
                        <Select
                            id="project_id"
                            value={filters.project_id}
                            onChange={(event) => setFilters({ ...filters, project_id: event.target.value })}
                        >
                            <option value="">All projects</option>
                            {projects.map((project) => (
                                <option key={project.id} value={project.id}>
                                    {project.key} · {project.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Button type="submit">Show</Button>
                </form>
            </Card>

            <div className="mb-6 grid gap-4 sm:grid-cols-4">
                <Stat label="Completed" value={String(overall.completed)} />
                <Stat label="Average" value={formatHours(overall.average_hours)} />
                <Stat label="Median" value={formatHours(overall.median_hours)} />
                <Stat label="90th percentile" value={formatHours(overall.p90_hours)} />
            </div>

            <Card
                title="Weekly trend"
                className="mb-6"
                actions={
                    <div className="inline-flex rounded-md border border-zinc-200 p-0.5 text-xs" role="group">
                        {metrics.map(([value, label]) => (
                            <button
                                key={value}
                                type="button"
                                aria-pressed={metric === value}
                                onClick={() => setMetric(value)}
                                className={`rounded px-2 py-0.5 ${
                                    metric === value ? 'bg-zinc-900 text-white' : 'text-zinc-600 hover:text-zinc-900'
                                }`}
                            >
                                {label}
                            </button>
                        ))}
                    </div>
                }
            >
                {weeks.length === 0 ? (
                    <EmptyState>No weeks in this period.</EmptyState>
                ) : (
                    <WeeklyChart weeks={weeks} metric={metric} />
                )}
            </Card>

            <Card title="By week">
                {weeks.length === 0 ? (
                    <EmptyState>No weeks in this period.</EmptyState>
                ) : (
                    <Table head={['Week of', 'Completed', 'Average', 'Median', '90th percentile']}>
                        {weeks.map((week) => (
                            <tr key={week.week_start} className={week.completed === 0 ? 'text-zinc-400' : ''}>
                                <Td className="whitespace-nowrap">{week.week_start}</Td>
                                <Td className="tabular-nums">{week.completed}</Td>
                                <Td className="tabular-nums">{formatHours(week.average_hours)}</Td>
                                <Td className="tabular-nums">{formatHours(week.median_hours)}</Td>
                                <Td className="tabular-nums">{formatHours(week.p90_hours)}</Td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Card>
        </AppLayout>
    );
}

function Stat({ label, value }: { label: string; value: string }) {
    return (
        <Card>
            <p className="text-xs text-zinc-500">{label}</p>
            <p className="text-2xl font-semibold tabular-nums">{value}</p>
        </Card>
    );
}

const chart = { width: 720, height: 240, left: 44, right: 8, top: 12, bottom: 28 };

/** Rounds the axis maximum up to 1, 2 or 5 times a power of ten so the gridlines land on round numbers. */
function niceCeiling(value: number): number {
    if (value <= 0) return 1;
    const magnitude = 10 ** Math.floor(Math.log10(value));
    const step = [1, 2, 5, 10].find((factor) => factor * magnitude >= value) ?? 10;
    return step * magnitude;
}

function WeeklyChart({ weeks, metric }: { weeks: Week[]; metric: Metric }) {
    const plotWidth = chart.width - chart.left - chart.right;
    const plotHeight = chart.height - chart.top - chart.bottom;
    const max = niceCeiling(Math.max(0, ...weeks.map((week) => week[metric] ?? 0)));
    const band = plotWidth / weeks.length;
    const barWidth = Math.max(2, band * 0.7);
    const labelEvery = Math.ceil(weeks.length / 8);
    const y = (hours: number) => chart.top + plotHeight - (hours / max) * plotHeight;
    const label = metrics.find(([value]) => value === metric)?.[1] ?? '';

    return (
        <svg
            viewBox={`0 0 ${chart.width} ${chart.height}`}
            className="h-auto w-full"
            role="img"
            aria-label={`${label} cycle time in hours by week`}
        >
            {[0, max / 2, max].map((tick) => (
                <g key={tick}>
                    <line
                        x1={chart.left}
                        x2={chart.width - chart.right}
                        y1={y(tick)}
                        y2={y(tick)}
                        className="stroke-zinc-200"
                        strokeDasharray={tick === 0 ? undefined : '3 3'}
                    />
                    <text
                        x={chart.left - 6}
                        y={y(tick)}
                        textAnchor="end"
                        dominantBaseline="middle"
                        className="fill-zinc-500 text-[11px]"
                    >
                        {Number.isInteger(tick) ? tick : tick.toFixed(1)}h
                    </text>
                </g>
            ))}
            {weeks.map((week, index) => {
                const value = week[metric];
                const x = chart.left + index * band + (band - barWidth) / 2;
                return (
                    <g key={week.week_start}>
                        <title>
                            {`Week of ${week.week_start}: ${value === null ? 'no completed tasks' : `${formatHours(value)} (${week.completed} completed)`}`}
                        </title>
                        {/* A transparent full-height band keeps the tooltip reachable for short and empty weeks. */}
                        <rect
                            x={chart.left + index * band}
                            y={chart.top}
                            width={band}
                            height={plotHeight}
                            className="fill-transparent"
                        />
                        {value !== null && (
                            <rect
                                x={x}
                                y={y(value)}
                                width={barWidth}
                                height={Math.max(1, chart.top + plotHeight - y(value))}
                                rx={2}
                                className="fill-zinc-700"
                            />
                        )}
                        {index % labelEvery === 0 && (
                            <text
                                x={chart.left + index * band + band / 2}
                                y={chart.height - chart.bottom + 16}
                                textAnchor="middle"
                                className="fill-zinc-500 text-[11px]"
                            >
                                {week.week_start.slice(5)}
                            </text>
                        )}
                    </g>
                );
            })}
        </svg>
    );
}
