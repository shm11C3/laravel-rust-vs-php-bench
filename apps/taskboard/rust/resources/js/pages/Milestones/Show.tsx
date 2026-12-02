import { Link, router } from '@inertiajs/react';

import { Badge } from '../../components/badges';
import { Button, buttonClass } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import TaskList from '../../components/TaskList';
import { Card, EmptyState, PageHeader, ProgressBar } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { BurndownPoint, Milestone, Project, TaskSummary } from '../../types';

interface Props {
    project: Project;
    milestone: Milestone;
    tasks: TaskSummary[];
    burndown: BurndownPoint[];
}

export default function MilestonesShow({ project, milestone, tasks, burndown }: Props) {
    const writable = !project.archived_at;
    const closed = milestone.closed_at !== null;
    const { total, done, percent } = milestone.progress;

    const toggleClosure = () => {
        if (closed) router.delete(`/milestones/${milestone.id}/closure`, { preserveScroll: true });
        else router.post(`/milestones/${milestone.id}/closure`, {}, { preserveScroll: true });
    };

    const destroy = () => {
        if (confirm(`Delete the milestone "${milestone.name}"? Its tasks stay, without a milestone.`)) {
            router.delete(`/milestones/${milestone.id}`);
        }
    };

    return (
        <AppLayout title={`${milestone.name} - ${project.name}`}>
            <ProjectNav project={project} current="milestones" />
            <PageHeader
                title={
                    <span className="inline-flex flex-wrap items-center gap-2">
                        {milestone.name}
                        {closed && <Badge tone="gray">Closed</Badge>}
                    </span>
                }
                subtitle={`${milestone.starts_on ?? 'No start date'} → ${milestone.due_on ?? 'no due date'}`}
                actions={
                    <>
                        <Link href={`/projects/${project.id}/milestones`} className={buttonClass('ghost')}>
                            All milestones
                        </Link>
                        {writable && (
                            <Button variant="secondary" onClick={toggleClosure}>
                                {closed ? 'Reopen' : 'Close milestone'}
                            </Button>
                        )}
                        {writable && (
                            <Button variant="danger" onClick={destroy}>
                                Delete
                            </Button>
                        )}
                    </>
                }
            />
            <div className="grid gap-6 lg:grid-cols-3">
                <div className="flex flex-col gap-6 lg:col-span-2">
                    <Card title="Burndown">
                        <Burndown points={burndown} />
                    </Card>
                    <Card title={`Tasks (${tasks.length})`}>
                        <TaskList tasks={tasks} empty="No tasks in this milestone yet." />
                    </Card>
                </div>
                <div className="flex flex-col gap-6">
                    <Card title="Progress">
                        <p className="mb-2 text-2xl font-semibold">{percent}%</p>
                        <ProgressBar percent={percent} label="Milestone progress" />
                        <p className="mt-2 text-xs text-zinc-500">
                            {done} of {total} tasks done
                        </p>
                    </Card>
                    {milestone.description && (
                        <Card title="Description">
                            <p className="text-sm whitespace-pre-line text-zinc-700">{milestone.description}</p>
                        </Card>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}

const width = 600;
const height = 220;
const pad = { top: 12, right: 16, bottom: 28, left: 36 };

function Burndown({ points }: { points: BurndownPoint[] }) {
    if (points.length === 0) return <EmptyState>No burndown data for this period.</EmptyState>;

    const max = Math.max(1, ...points.map((point) => point.remaining));
    const plotWidth = width - pad.left - pad.right;
    const plotHeight = height - pad.top - pad.bottom;
    const x = (index: number) =>
        pad.left + (points.length === 1 ? plotWidth / 2 : (index / (points.length - 1)) * plotWidth);
    const y = (remaining: number) => pad.top + plotHeight - (remaining / max) * plotHeight;
    const line = points.map((point, index) => `${x(index)},${y(point.remaining)}`).join(' ');
    const first = points[0];
    const last = points[points.length - 1];

    return (
        <svg
            viewBox={`0 0 ${width} ${height}`}
            className="h-auto w-full"
            role="img"
            aria-label={`Burndown from ${first.date} to ${last.date}: ${first.remaining} to ${last.remaining} open tasks`}
        >
            <line
                x1={pad.left}
                y1={pad.top + plotHeight}
                x2={width - pad.right}
                y2={pad.top + plotHeight}
                className="stroke-zinc-300"
            />
            <line x1={pad.left} y1={pad.top} x2={pad.left} y2={pad.top + plotHeight} className="stroke-zinc-300" />
            <line
                x1={x(0)}
                y1={y(first.remaining)}
                x2={x(points.length - 1)}
                y2={y(0)}
                className="stroke-zinc-300"
                strokeDasharray="4 4"
            />
            <polyline points={line} fill="none" className="stroke-sky-600" strokeWidth={2} strokeLinejoin="round" />
            {points.map((point, index) => (
                <circle key={point.date} cx={x(index)} cy={y(point.remaining)} r={2.5} className="fill-sky-600">
                    <title>{`${point.date}: ${point.remaining} open`}</title>
                </circle>
            ))}
            <text x={pad.left - 6} y={pad.top + 4} textAnchor="end" className="fill-zinc-500 text-[10px]">
                {max}
            </text>
            <text x={pad.left - 6} y={pad.top + plotHeight} textAnchor="end" className="fill-zinc-500 text-[10px]">
                0
            </text>
            <text x={pad.left} y={height - 8} className="fill-zinc-500 text-[10px]">
                {first.date}
            </text>
            {points.length > 1 && (
                <text x={width - pad.right} y={height - 8} textAnchor="end" className="fill-zinc-500 text-[10px]">
                    {last.date}
                </text>
            )}
        </svg>
    );
}
