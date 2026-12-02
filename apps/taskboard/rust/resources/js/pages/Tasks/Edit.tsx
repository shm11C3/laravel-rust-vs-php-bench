import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, buttonClass, Field } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import TaskFields, { MilestoneSelect, type TaskFieldValues } from '../../components/TaskFields';
import { Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { LabelRef, MilestoneRef, Project, TaskDetail, UserRef } from '../../types';

interface Props {
    task: TaskDetail;
    project: Project;
    members: UserRef[];
    labels: LabelRef[];
    milestones?: MilestoneRef[];
}

export default function TasksEdit({ task, project, milestones = [] }: Props) {
    const form = useForm<TaskFieldValues & { milestone_id: number | null }>({
        title: task.title,
        description: task.description,
        priority: task.priority,
        due_on: task.due_on,
        estimate_minutes: task.estimate_minutes,
        recurrence: task.recurrence,
        milestone_id: task.milestone_id ?? null,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/tasks/${task.id}`);
    };

    return (
        <AppLayout title={`Edit ${task.key}`}>
            <ProjectNav project={project} current="tasks" />
            <PageHeader title={`Edit ${task.key}`} subtitle="Change the column and assignee from the task page." />
            <Card className="max-w-3xl">
                <form onSubmit={submit} className="grid gap-4 sm:grid-cols-2">
                    <TaskFields
                        data={form.data}
                        errors={form.errors}
                        onChange={(key, value) => form.setData((data) => ({ ...data, [key]: value }))}
                    />
                    <Field label="Milestone" htmlFor="milestone_id" error={form.errors.milestone_id}>
                        <MilestoneSelect
                            id="milestone_id"
                            value={form.data.milestone_id}
                            milestones={milestones}
                            onChange={(value) => form.setData('milestone_id', value)}
                        />
                    </Field>
                    <div className="flex gap-2 sm:col-span-2">
                        <Button type="submit" disabled={form.processing}>
                            Save
                        </Button>
                        <Link href={`/tasks/${task.id}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
