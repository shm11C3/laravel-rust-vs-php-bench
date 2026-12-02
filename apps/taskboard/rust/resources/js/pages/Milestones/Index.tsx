import { Link, router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Badge } from '../../components/badges';
import { Button } from '../../components/form';
import MilestoneFields, { milestoneData, type MilestoneData } from '../../components/MilestoneFields';
import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, ProgressBar } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { isOverdue, todayIn } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { Milestone, Project } from '../../types';

interface Props {
    project: Project;
    milestones: Milestone[];
}

const options = { preserveScroll: true };

export default function MilestonesIndex({ project, milestones }: Props) {
    const writable = !project.archived_at;
    const form = useForm<MilestoneData>(milestoneData());

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/projects/${project.id}/milestones`, { ...options, onSuccess: () => form.reset() });
    };

    return (
        <AppLayout title={`Milestones - ${project.name}`}>
            <ProjectNav project={project} current="milestones" />
            <PageHeader title="Milestones" />
            <div className="grid gap-6 lg:grid-cols-3">
                <div className="flex flex-col gap-4 lg:col-span-2">
                    {milestones.length === 0 && (
                        <Card>
                            <EmptyState>No milestones yet.</EmptyState>
                        </Card>
                    )}
                    {milestones.map((milestone) => (
                        <MilestoneCard key={milestone.id} milestone={milestone} writable={writable} />
                    ))}
                </div>
                {writable && (
                    <Card title="New milestone">
                        <form onSubmit={submit} className="flex flex-col gap-3">
                            <MilestoneFields form={form} idPrefix="new-milestone" />
                            <Button type="submit" disabled={form.processing}>
                                Create milestone
                            </Button>
                        </form>
                    </Card>
                )}
            </div>
        </AppLayout>
    );
}

function MilestoneCard({ milestone, writable }: { milestone: Milestone; writable: boolean }) {
    const today = todayIn(useTimezone());
    const [editing, setEditing] = useState(false);
    const form = useForm<MilestoneData>(milestoneData(milestone));
    const closed = milestone.closed_at !== null;
    const { total, done, percent } = milestone.progress;

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/milestones/${milestone.id}`, { ...options, onSuccess: () => setEditing(false) });
    };

    const startEditing = () => {
        form.setData(milestoneData(milestone));
        form.clearErrors();
        setEditing(true);
    };

    const toggleClosure = () => {
        if (closed) router.delete(`/milestones/${milestone.id}/closure`);
        else router.post(`/milestones/${milestone.id}/closure`);
    };

    const destroy = () => {
        if (confirm(`Delete the milestone "${milestone.name}"? Its tasks stay, without a milestone.`)) {
            router.delete(`/milestones/${milestone.id}`, options);
        }
    };

    return (
        <Card
            title={
                <span className="inline-flex flex-wrap items-center gap-2">
                    <Link href={`/milestones/${milestone.id}`} className="hover:underline">
                        {milestone.name}
                    </Link>
                    {closed ? (
                        <Badge tone="gray">Closed</Badge>
                    ) : (
                        isOverdue(milestone.due_on, null, today) && <Badge tone="red">Overdue</Badge>
                    )}
                </span>
            }
            actions={
                writable &&
                !editing && (
                    <span className="flex gap-1">
                        <Button variant="ghost" size="sm" onClick={startEditing}>
                            Edit
                        </Button>
                        <Button variant="ghost" size="sm" onClick={toggleClosure}>
                            {closed ? 'Reopen' : 'Close'}
                        </Button>
                        <Button variant="danger" size="sm" onClick={destroy}>
                            Delete
                        </Button>
                    </span>
                )
            }
        >
            {editing ? (
                <form onSubmit={submit} className="flex flex-col gap-3">
                    <MilestoneFields form={form} idPrefix={`milestone-${milestone.id}`} />
                    <div className="flex gap-2">
                        <Button type="submit" size="sm" disabled={form.processing}>
                            Save
                        </Button>
                        <Button variant="ghost" size="sm" onClick={() => setEditing(false)}>
                            Cancel
                        </Button>
                    </div>
                </form>
            ) : (
                <div className="flex flex-col gap-2">
                    {milestone.description && (
                        <p className="text-sm whitespace-pre-line text-zinc-600">{milestone.description}</p>
                    )}
                    <ProgressBar percent={percent} label={`${milestone.name} progress`} />
                    <div className="flex flex-wrap justify-between gap-2 text-xs text-zinc-500">
                        <span>
                            {done} of {total} tasks done · {percent}%
                        </span>
                        <span>
                            {milestone.starts_on ?? '…'} → {milestone.due_on ?? 'no due date'}
                        </span>
                    </div>
                </div>
            )}
        </Card>
    );
}
