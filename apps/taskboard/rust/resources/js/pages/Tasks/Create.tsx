import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { LabelChip } from '../../components/badges';
import { Button, buttonClass, Field, InputError, numberOrNull, Select } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import TaskFields, { MilestoneSelect, type TaskFieldValues } from '../../components/TaskFields';
import { Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { ColumnRef, LabelRef, MilestoneRef, Project, UserRef } from '../../types';

interface Props {
    project: Project;
    columns: ColumnRef[];
    members: UserRef[];
    labels: LabelRef[];
    milestones?: MilestoneRef[];
}

interface CreateTaskData extends TaskFieldValues {
    column_id: number | null;
    assignee_id: number | null;
    milestone_id: number | null;
    label_ids: number[];
}

export default function TasksCreate({ project, columns, members, labels, milestones = [] }: Props) {
    const form = useForm<CreateTaskData>({
        title: '',
        description: null,
        column_id: null,
        priority: 'none',
        assignee_id: null,
        due_on: null,
        estimate_minutes: null,
        recurrence: 'none',
        milestone_id: null,
        label_ids: [],
    });

    const toggleLabel = (id: number) =>
        form.setData(
            'label_ids',
            form.data.label_ids.includes(id)
                ? form.data.label_ids.filter((labelId) => labelId !== id)
                : [...form.data.label_ids, id],
        );

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/projects/${project.id}/tasks`);
    };

    return (
        <AppLayout title={`New task - ${project.name}`}>
            <ProjectNav project={project} current="tasks" />
            <PageHeader title="New task" />
            <Card className="max-w-3xl">
                <form onSubmit={submit} className="grid gap-4 sm:grid-cols-2">
                    <TaskFields
                        data={form.data}
                        errors={form.errors}
                        onChange={(key, value) => form.setData((data) => ({ ...data, [key]: value }))}
                    />
                    <Field label="Column" htmlFor="column_id" error={form.errors.column_id}>
                        <Select
                            id="column_id"
                            value={form.data.column_id ?? ''}
                            onChange={(event) => form.setData('column_id', numberOrNull(event.target.value))}
                        >
                            <option value="">First column</option>
                            {columns.map((column) => (
                                <option key={column.id} value={column.id}>
                                    {column.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Assignee" htmlFor="assignee_id" error={form.errors.assignee_id}>
                        <Select
                            id="assignee_id"
                            value={form.data.assignee_id ?? ''}
                            onChange={(event) => form.setData('assignee_id', numberOrNull(event.target.value))}
                        >
                            <option value="">Unassigned</option>
                            {members.map((member) => (
                                <option key={member.id} value={member.id}>
                                    {member.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="Milestone" htmlFor="milestone_id" error={form.errors.milestone_id}>
                        <MilestoneSelect
                            id="milestone_id"
                            value={form.data.milestone_id}
                            milestones={milestones}
                            onChange={(value) => form.setData('milestone_id', value)}
                        />
                    </Field>
                    {labels.length > 0 && (
                        <fieldset className="sm:col-span-2">
                            <legend className="mb-1 text-xs font-medium text-zinc-700">Labels</legend>
                            <div className="flex flex-wrap gap-3">
                                {labels.map((label) => (
                                    <label key={label.id} className="inline-flex items-center gap-1.5">
                                        <input
                                            type="checkbox"
                                            className="size-4 rounded border-zinc-300"
                                            checked={form.data.label_ids.includes(label.id)}
                                            onChange={() => toggleLabel(label.id)}
                                        />
                                        <LabelChip label={label} />
                                    </label>
                                ))}
                            </div>
                            <InputError message={form.errors.label_ids} />
                        </fieldset>
                    )}
                    <div className="flex gap-2 sm:col-span-2">
                        <Button type="submit" disabled={form.processing}>
                            Create task
                        </Button>
                        <Link href={`/projects/${project.id}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
