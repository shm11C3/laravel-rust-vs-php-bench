import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { Badge, LabelChip, Labels, PriorityBadge } from '../../components/badges';
import {
    Button,
    buttonClass,
    Checkbox,
    InputError,
    numberOrNull,
    Select,
    TextArea,
    TextInput,
} from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { MilestoneSelect } from '../../components/TaskFields';
import TaskList from '../../components/TaskList';
import { Card, EmptyState, ErrorBanner } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { describeActivity, formatBytes, formatDateTime, formatMinutes, humanize } from '../../lib/format';
import { firstError, useTimezone } from '../../lib/shared';
import type {
    Activity,
    Attachment,
    ChecklistItem,
    ColumnRef,
    Comment,
    LabelRef,
    TaskCustomField,
    MilestoneRef,
    ProjectRef,
    TaskDependency,
    TaskDetail,
    TaskSummary,
    UserRef,
} from '../../types';

interface Props {
    task: TaskDetail;
    project: ProjectRef;
    subtasks: TaskSummary[];
    checklist_items: ChecklistItem[];
    comments: Comment[];
    attachments: Attachment[];
    time_total_minutes: number;
    watchers: UserRef[];
    is_watching: boolean;
    labels: LabelRef[];
    columns: ColumnRef[];
    members: UserRef[];
    activities: Activity[];
    can: { update: boolean; comment: boolean };
    milestones?: MilestoneRef[];
    blocked_by?: TaskDependency[];
    blocking?: TaskDependency[];
    custom_fields?: TaskCustomField[];
}

const options = { preserveScroll: true };

export default function TasksShow(props: Props) {
    const { task, project, can, columns, members } = props;
    const { milestones = [], blocked_by = [], blocking = [], custom_fields = [] } = props;
    const archived = project.archived_at !== null;
    const writable = can.update && !archived;
    const commentable = can.comment && !archived;
    const { errors } = usePage().props;
    const openBlockers = blocked_by.filter((dependency) => dependency.task.completed_at === null).length;

    const toggleCompletion = () => {
        if (task.completed_at) router.delete(`/tasks/${task.id}/completion`, options);
        else router.post(`/tasks/${task.id}/completion`, {}, options);
    };

    const toggleWatching = () => {
        if (props.is_watching) router.delete(`/tasks/${task.id}/watcher`, options);
        else router.post(`/tasks/${task.id}/watcher`, {}, options);
    };

    const destroy = () => {
        const subtasks = task.subtasks_count > 0 ? ` and its ${task.subtasks_count} subtasks` : '';
        if (confirm(`Delete ${task.key}${subtasks}?`)) router.delete(`/tasks/${task.id}`);
    };

    const columnName = (id: unknown) =>
        typeof id === 'string' ? id : (columns.find((column) => column.id === id)?.name ?? `#${String(id)}`);

    return (
        <AppLayout title={`${task.key} ${task.title}`}>
            <ProjectNav project={project} current="board" />

            <div className="mb-6 flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    {task.parent && (
                        <Link href={`/tasks/${task.parent.id}`} className="text-xs text-zinc-500 hover:underline">
                            ↑ {task.parent.key} {task.parent.title}
                        </Link>
                    )}
                    <h1 className="flex flex-wrap items-center gap-2 text-xl font-semibold">
                        <span className="font-mono text-base text-zinc-500">{task.key}</span>
                        <span className={task.completed_at ? 'text-zinc-500 line-through' : ''}>{task.title}</span>
                        {task.completed_at && <Badge tone="green">Done</Badge>}
                        {!task.completed_at && openBlockers > 0 && <Badge tone="red">Blocked</Badge>}
                    </h1>
                </div>
                <div className="flex flex-wrap gap-2">
                    {writable && (
                        <Button variant={task.completed_at ? 'secondary' : 'primary'} onClick={toggleCompletion}>
                            {task.completed_at ? 'Reopen' : 'Mark complete'}
                        </Button>
                    )}
                    {commentable && (
                        <Button variant="secondary" onClick={toggleWatching}>
                            {props.is_watching ? 'Unwatch' : 'Watch'}
                        </Button>
                    )}
                    {writable && (
                        <Link href={`/tasks/${task.id}/edit`} className={buttonClass('secondary')}>
                            Edit
                        </Link>
                    )}
                    {writable && (
                        <Button variant="danger" onClick={destroy}>
                            Delete
                        </Button>
                    )}
                </div>
            </div>

            <ErrorBanner message={firstError(errors.task)} />

            <div className="grid gap-6 lg:grid-cols-3">
                <div className="flex flex-col gap-6 lg:col-span-2">
                    <Card title="Description">
                        {task.description ? (
                            <p className="text-sm whitespace-pre-line text-zinc-700">{task.description}</p>
                        ) : (
                            <p className="text-sm text-zinc-400">No description.</p>
                        )}
                    </Card>
                    <Checklist taskId={task.id} items={props.checklist_items} writable={writable} />
                    <Subtasks task={task} subtasks={props.subtasks} writable={writable} />
                    <Dependencies taskId={task.id} blockedBy={blocked_by} blocking={blocking} writable={writable} />
                    <Comments taskId={task.id} comments={props.comments} commentable={commentable} />
                    <Attachments taskId={task.id} attachments={props.attachments} writable={writable} />
                    <Card title="Activity">
                        {props.activities.length === 0 ? (
                            <EmptyState>No activity yet.</EmptyState>
                        ) : (
                            <ActivityList activities={props.activities} columnName={columnName} />
                        )}
                    </Card>
                </div>

                <div className="flex flex-col gap-6">
                    <Details
                        task={task}
                        columns={columns}
                        members={members}
                        milestones={milestones}
                        writable={writable}
                    />
                    <TaskLabels taskId={task.id} current={task.labels} labels={props.labels} writable={writable} />
                    {custom_fields.length > 0 && (
                        <CustomFields
                            key={custom_fields.map((field) => `${field.id}:${fieldText(field.value)}`).join('|')}
                            taskId={task.id}
                            fields={custom_fields}
                            writable={writable}
                        />
                    )}
                    <Card
                        title="Time"
                        actions={
                            <Link
                                href={`/tasks/${task.id}/time-entries`}
                                className="text-xs text-zinc-600 hover:underline"
                            >
                                Log time
                            </Link>
                        }
                    >
                        <p className="text-2xl font-semibold">{formatMinutes(props.time_total_minutes)}</p>
                        {task.estimate_minutes !== null && (
                            <p className="text-xs text-zinc-500">of {formatMinutes(task.estimate_minutes)} estimated</p>
                        )}
                    </Card>
                    <Card title={`Watchers (${props.watchers.length})`}>
                        {props.watchers.length === 0 ? (
                            <EmptyState>Nobody is watching.</EmptyState>
                        ) : (
                            <ul className="flex flex-wrap gap-1.5">
                                {props.watchers.map((watcher) => (
                                    <li key={watcher.id}>
                                        <Badge>{watcher.name}</Badge>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                </div>
            </div>
        </AppLayout>
    );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
    return (
        <>
            <dt className="pt-1.5 text-xs text-zinc-500">{label}</dt>
            <dd className="col-span-2 text-sm">{children}</dd>
        </>
    );
}

interface DetailsProps {
    task: TaskDetail;
    columns: ColumnRef[];
    members: UserRef[];
    milestones: MilestoneRef[];
    writable: boolean;
}

function Details({ task, columns, members, milestones, writable }: DetailsProps) {
    const [errors, setErrors] = useState<Record<string, string>>({});

    const assign = (assigneeId: number | null) => {
        router.put(
            `/tasks/${task.id}/assignment`,
            { assignee_id: assigneeId },
            { ...options, onError: setErrors, onSuccess: () => setErrors({}) },
        );
    };

    const move = (columnId: number) => {
        router.post(`/tasks/${task.id}/move`, { column_id: columnId, position: null }, { onError: setErrors });
    };

    // The update endpoint takes the whole field set, so the current values travel with the new milestone.
    const setMilestone = (milestoneId: number | null) => {
        router.put(
            `/tasks/${task.id}`,
            {
                title: task.title,
                description: task.description,
                priority: task.priority,
                due_on: task.due_on,
                estimate_minutes: task.estimate_minutes,
                recurrence: task.recurrence,
                milestone_id: milestoneId,
            },
            { ...options, onError: setErrors, onSuccess: () => setErrors({}) },
        );
    };

    const milestoneName =
        task.milestone_id === null
            ? null
            : (milestones.find((milestone) => milestone.id === task.milestone_id)?.name ??
              `Milestone #${task.milestone_id}`);

    return (
        <Card title="Details">
            <dl className="grid grid-cols-3 gap-2">
                <Row label="Column">
                    {writable ? (
                        <>
                            <Select
                                aria-label="Column"
                                value={task.column.id}
                                onChange={(event) => move(Number(event.target.value))}
                            >
                                {columns.map((column) => (
                                    <option key={column.id} value={column.id}>
                                        {column.name}
                                    </option>
                                ))}
                            </Select>
                            <InputError message={errors.column_id} />
                        </>
                    ) : (
                        task.column.name
                    )}
                </Row>
                <Row label="Assignee">
                    {writable ? (
                        <>
                            <Select
                                aria-label="Assignee"
                                value={task.assignee?.id ?? ''}
                                onChange={(event) => assign(numberOrNull(event.target.value))}
                            >
                                <option value="">Unassigned</option>
                                {members.map((member) => (
                                    <option key={member.id} value={member.id}>
                                        {member.name}
                                    </option>
                                ))}
                            </Select>
                            <InputError message={errors.assignee_id} />
                        </>
                    ) : (
                        (task.assignee?.name ?? 'Unassigned')
                    )}
                </Row>
                <Row label="Milestone">
                    {writable ? (
                        <>
                            <MilestoneSelect
                                value={task.milestone_id}
                                milestones={milestones}
                                onChange={setMilestone}
                            />
                            {task.milestone_id !== null && (
                                <Link
                                    href={`/milestones/${task.milestone_id}`}
                                    className="mt-1 inline-block text-xs text-zinc-600 hover:underline"
                                >
                                    View milestone
                                </Link>
                            )}
                            <InputError message={errors.milestone_id} />
                        </>
                    ) : task.milestone_id !== null ? (
                        <Link href={`/milestones/${task.milestone_id}`} className="hover:underline">
                            {milestoneName}
                        </Link>
                    ) : (
                        '—'
                    )}
                </Row>
                <Row label="Priority">
                    {task.priority === 'none' ? 'None' : <PriorityBadge priority={task.priority} />}
                </Row>
                <Row label="Due">{task.due_on ?? '—'}</Row>
                <Row label="Estimate">
                    {task.estimate_minutes !== null ? formatMinutes(task.estimate_minutes) : '—'}
                </Row>
                <Row label="Repeats">{task.recurrence === 'none' ? 'No' : humanize(task.recurrence)}</Row>
                <Row label="Reporter">{task.reporter?.name ?? '—'}</Row>
            </dl>
        </Card>
    );
}

const fieldText = (value: TaskCustomField['value']) => (value === null ? '' : String(value));

/** Typed JSON for one field: numbers as numbers, an emptied input as null. */
function customFieldValue(field: TaskCustomField, text: string): string | number | null {
    const trimmed = field.kind === 'text' ? text : text.trim();
    if (trimmed === '') return null;
    return field.kind === 'number' ? Number(trimmed) : trimmed;
}

interface CustomFieldsProps {
    taskId: number;
    fields: TaskCustomField[];
    writable: boolean;
}

function CustomFields({ taskId, fields, writable }: CustomFieldsProps) {
    const initial = Object.fromEntries(fields.map((field) => [field.id, fieldText(field.value)]));
    const [draft, setDraft] = useState<Record<number, string>>(initial);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const changed = fields.filter((field) => draft[field.id] !== initial[field.id]);

    // Only edited fields travel, so an untouched empty required field does not block saving the others.
    const submit = (event: FormEvent) => {
        event.preventDefault();
        const values = Object.fromEntries(
            changed.map((field) => [field.id, customFieldValue(field, draft[field.id] ?? '')]),
        );
        router.put(
            `/tasks/${taskId}/custom-fields`,
            { values },
            {
                ...options,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: setErrors,
                onSuccess: () => setErrors({}),
            },
        );
    };

    if (!writable) {
        return (
            <Card title="Custom fields">
                <dl className="grid grid-cols-3 gap-2">
                    {fields.map((field) => (
                        <Row key={field.id} label={field.name}>
                            {fieldText(field.value) || '—'}
                        </Row>
                    ))}
                </dl>
            </Card>
        );
    }

    return (
        <Card title="Custom fields">
            <form onSubmit={submit} className="flex flex-col gap-3">
                {fields.map((field) => {
                    const id = `custom-field-${field.id}`;
                    const value = draft[field.id] ?? '';
                    const set = (next: string) => setDraft({ ...draft, [field.id]: next });
                    return (
                        <div key={field.id}>
                            <label htmlFor={id} className="mb-1 block text-xs font-medium text-zinc-700">
                                {field.name}
                                {field.required && <span className="ml-0.5 text-red-600">*</span>}
                            </label>
                            {field.kind === 'select' ? (
                                <Select id={id} value={value} onChange={(event) => set(event.target.value)}>
                                    <option value="">—</option>
                                    {(field.options ?? []).map((option) => (
                                        <option key={option} value={option}>
                                            {option}
                                        </option>
                                    ))}
                                </Select>
                            ) : (
                                <TextInput
                                    id={id}
                                    type={field.kind === 'text' ? 'text' : field.kind}
                                    step={field.kind === 'number' ? 'any' : undefined}
                                    maxLength={field.kind === 'text' ? 500 : undefined}
                                    value={value}
                                    onChange={(event) => set(event.target.value)}
                                />
                            )}
                            <InputError message={errors[`values.${field.id}`]} />
                        </div>
                    );
                })}
                <InputError message={errors.values} />
                <div>
                    <Button type="submit" size="sm" disabled={processing || changed.length === 0}>
                        Save fields
                    </Button>
                </div>
            </form>
        </Card>
    );
}

interface TaskLabelsProps {
    taskId: number;
    current: LabelRef[];
    labels: LabelRef[];
    writable: boolean;
}

function TaskLabels({ taskId, current, labels, writable }: TaskLabelsProps) {
    const [editing, setEditing] = useState(false);
    const form = useForm({ label_ids: current.map((label) => label.id) });

    const toggle = (id: number) =>
        form.setData(
            'label_ids',
            form.data.label_ids.includes(id)
                ? form.data.label_ids.filter((labelId) => labelId !== id)
                : [...form.data.label_ids, id],
        );

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/tasks/${taskId}/labels`, { ...options, onSuccess: () => setEditing(false) });
    };

    const startEditing = () => {
        form.setData(
            'label_ids',
            current.map((label) => label.id),
        );
        setEditing(true);
    };

    return (
        <Card
            title="Labels"
            actions={
                writable &&
                !editing && (
                    <button type="button" className="text-xs text-zinc-600 hover:underline" onClick={startEditing}>
                        Change
                    </button>
                )
            }
        >
            {editing ? (
                <form onSubmit={submit} className="flex flex-col gap-2">
                    {labels.length === 0 && <p className="text-sm text-zinc-500">This project has no labels yet.</p>}
                    {labels.map((label) => (
                        <label key={label.id} className="inline-flex items-center gap-2">
                            <input
                                type="checkbox"
                                className="size-4 rounded border-zinc-300"
                                checked={form.data.label_ids.includes(label.id)}
                                onChange={() => toggle(label.id)}
                            />
                            <LabelChip label={label} />
                        </label>
                    ))}
                    <InputError message={form.errors.label_ids} />
                    <div className="flex gap-2">
                        <Button type="submit" size="sm" disabled={form.processing}>
                            Save labels
                        </Button>
                        <Button variant="ghost" size="sm" onClick={() => setEditing(false)}>
                            Cancel
                        </Button>
                    </div>
                </form>
            ) : current.length === 0 ? (
                <p className="text-sm text-zinc-400">No labels.</p>
            ) : (
                <Labels labels={current} />
            )}
        </Card>
    );
}

function Checklist({ taskId, items, writable }: { taskId: number; items: ChecklistItem[]; writable: boolean }) {
    const form = useForm({ body: '' });
    const done = items.filter((item) => item.is_done).length;

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/tasks/${taskId}/checklist-items`, { ...options, onSuccess: () => form.reset() });
    };

    return (
        <Card title={items.length > 0 ? `Checklist (${done}/${items.length})` : 'Checklist'}>
            {items.length > 0 && (
                <ul className="mb-3 flex flex-col gap-1">
                    {items.map((item) => (
                        <li key={item.id} className="group flex items-center gap-2">
                            <Checkbox
                                label={
                                    <span className={item.is_done ? 'text-zinc-400 line-through' : ''}>
                                        {item.body}
                                    </span>
                                }
                                checked={item.is_done}
                                disabled={!writable}
                                onChange={(event) =>
                                    router.put(
                                        `/checklist-items/${item.id}`,
                                        { is_done: event.target.checked },
                                        options,
                                    )
                                }
                            />
                            {writable && (
                                <button
                                    type="button"
                                    aria-label={`Remove ${item.body}`}
                                    className="ml-auto text-xs text-zinc-400 opacity-0 group-hover:opacity-100 hover:text-red-600"
                                    onClick={() => router.delete(`/checklist-items/${item.id}`, options)}
                                >
                                    Remove
                                </button>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            {writable && (
                <form onSubmit={submit} className="flex gap-2">
                    <div className="flex-1">
                        <TextInput
                            aria-label="New checklist item"
                            placeholder="Add an item"
                            required
                            maxLength={500}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                        />
                        <InputError message={form.errors.body} />
                    </div>
                    <Button type="submit" variant="secondary" disabled={form.processing}>
                        Add
                    </Button>
                </form>
            )}
        </Card>
    );
}

function Subtasks({ task, subtasks, writable }: { task: TaskDetail; subtasks: TaskSummary[]; writable: boolean }) {
    const form = useForm({ title: '' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/tasks/${task.id}/subtasks`, { ...options, onSuccess: () => form.reset() });
    };

    if (task.parent_id !== null && subtasks.length === 0) return null;

    return (
        <Card title={`Subtasks (${subtasks.length})`}>
            <TaskList tasks={subtasks} empty="No subtasks." />
            {writable && task.parent_id === null && (
                <form onSubmit={submit} className="mt-3 flex gap-2">
                    <div className="flex-1">
                        <TextInput
                            aria-label="New subtask title"
                            placeholder="Add a subtask"
                            required
                            maxLength={200}
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                        <InputError message={form.errors.title} />
                        <InputError message={(form.errors as Record<string, string | undefined>).parent} />
                    </div>
                    <Button type="submit" variant="secondary" disabled={form.processing}>
                        Add
                    </Button>
                </form>
            )}
        </Card>
    );
}

interface DependenciesProps {
    taskId: number;
    blockedBy: TaskDependency[];
    blocking: TaskDependency[];
    writable: boolean;
}

function Dependencies({ taskId, blockedBy, blocking, writable }: DependenciesProps) {
    const form = useForm<{ blocked_by_id: number | null }>({ blocked_by_id: null });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/tasks/${taskId}/dependencies`, { ...options, onSuccess: () => form.reset() });
    };

    const remove = (dependency: TaskDependency) => {
        if (confirm(`Remove the dependency on ${dependency.task.key}?`)) {
            router.delete(`/task-dependencies/${dependency.id}`, options);
        }
    };

    const list = (dependencies: TaskDependency[], empty: string) =>
        dependencies.length === 0 ? (
            <p className="text-sm text-zinc-400">{empty}</p>
        ) : (
            <ul className="divide-y divide-zinc-100">
                {dependencies.map((dependency) => (
                    <li key={dependency.id} className="flex items-center gap-3 py-1.5 text-sm">
                        <span className="w-20 shrink-0 font-mono text-xs text-zinc-500">{dependency.task.key}</span>
                        <Link
                            href={`/tasks/${dependency.task.id}`}
                            className={`min-w-0 flex-1 truncate hover:underline ${
                                dependency.task.completed_at ? 'text-zinc-400 line-through' : ''
                            }`}
                        >
                            {dependency.task.title}
                        </Link>
                        {dependency.task.completed_at ? <Badge tone="green">Done</Badge> : <Badge>Open</Badge>}
                        {writable && (
                            <button
                                type="button"
                                className="text-xs text-zinc-400 hover:text-red-600"
                                onClick={() => remove(dependency)}
                            >
                                Remove
                            </button>
                        )}
                    </li>
                ))}
            </ul>
        );

    return (
        <Card title="Dependencies">
            <h3 className="mb-1 text-xs font-medium text-zinc-500 uppercase">Blocked by</h3>
            {list(blockedBy, 'Not blocked by any task.')}
            {writable && (
                <form onSubmit={submit} className="mt-2 flex gap-2">
                    <div className="flex-1">
                        <TextInput
                            type="number"
                            min={1}
                            required
                            aria-label="Blocking task ID"
                            placeholder="Task ID (the number in its /tasks/ URL)"
                            value={form.data.blocked_by_id ?? ''}
                            onChange={(event) => form.setData('blocked_by_id', numberOrNull(event.target.value))}
                        />
                        <InputError message={form.errors.blocked_by_id} />
                    </div>
                    <Button type="submit" variant="secondary" disabled={form.processing}>
                        Add blocker
                    </Button>
                </form>
            )}
            <h3 className="mt-4 mb-1 text-xs font-medium text-zinc-500 uppercase">Blocking</h3>
            {list(blocking, 'Not blocking any task.')}
        </Card>
    );
}

function Comments({ taskId, comments, commentable }: { taskId: number; comments: Comment[]; commentable: boolean }) {
    const form = useForm({ body: '' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/tasks/${taskId}/comments`, { ...options, onSuccess: () => form.reset() });
    };

    return (
        <Card title={`Comments (${comments.length})`}>
            {comments.length > 0 && (
                <ul className="mb-4 flex flex-col gap-4">
                    {comments.map((comment) => (
                        <CommentItem key={comment.id} comment={comment} />
                    ))}
                </ul>
            )}
            {commentable && (
                <form onSubmit={submit} className="flex flex-col gap-2">
                    <TextArea
                        aria-label="Comment"
                        placeholder="Write a comment. Mention people with @name."
                        rows={3}
                        required
                        maxLength={10000}
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                    />
                    <InputError message={form.errors.body} />
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            Comment
                        </Button>
                    </div>
                </form>
            )}
        </Card>
    );
}

function CommentItem({ comment }: { comment: Comment }) {
    const timezone = useTimezone();
    const [editing, setEditing] = useState(false);
    const form = useForm({ body: comment.body });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/comments/${comment.id}`, { ...options, onSuccess: () => setEditing(false) });
    };

    const destroy = () => {
        if (confirm('Delete this comment?')) router.delete(`/comments/${comment.id}`, options);
    };

    return (
        <li className="text-sm">
            <div className="mb-1 flex flex-wrap items-center gap-2">
                <span className="font-medium">{comment.user.name}</span>
                <span className="text-xs text-zinc-400">
                    {formatDateTime(comment.created_at, timezone)}
                    {comment.edited_at && ' (edited)'}
                </span>
                {comment.can_edit && !editing && (
                    <span className="ml-auto flex gap-2 text-xs">
                        <button
                            type="button"
                            className="text-zinc-500 hover:underline"
                            onClick={() => {
                                form.setData('body', comment.body);
                                setEditing(true);
                            }}
                        >
                            Edit
                        </button>
                        <button type="button" className="text-red-600 hover:underline" onClick={destroy}>
                            Delete
                        </button>
                    </span>
                )}
            </div>
            {editing ? (
                <form onSubmit={submit} className="flex flex-col gap-2">
                    <TextArea
                        aria-label="Edit comment"
                        rows={3}
                        required
                        maxLength={10000}
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                    />
                    <InputError message={form.errors.body} />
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
                <p className="whitespace-pre-line text-zinc-700">{comment.body}</p>
            )}
        </li>
    );
}

interface AttachmentsProps {
    taskId: number;
    attachments: Attachment[];
    writable: boolean;
}

function Attachments({ taskId, attachments, writable }: AttachmentsProps) {
    const timezone = useTimezone();
    const form = useForm<{ file: File | null }>({ file: null });
    const [inputKey, setInputKey] = useState(0);

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/tasks/${taskId}/attachments`, {
            ...options,
            forceFormData: true,
            onSuccess: () => {
                form.reset();
                setInputKey((key) => key + 1);
            },
        });
    };

    const destroy = (attachment: Attachment) => {
        if (confirm(`Delete ${attachment.filename}?`)) router.delete(`/attachments/${attachment.id}`, options);
    };

    return (
        <Card title={`Attachments (${attachments.length})`}>
            {attachments.length > 0 && (
                <ul className="mb-3 divide-y divide-zinc-100">
                    {attachments.map((attachment) => (
                        <li key={attachment.id} className="flex flex-wrap items-center gap-x-3 gap-y-1 py-2 text-sm">
                            {/* A file download, so a plain link rather than an Inertia visit. */}
                            <a href={`/attachments/${attachment.id}`} className="font-medium hover:underline">
                                {attachment.filename}
                            </a>
                            <span className="text-xs text-zinc-500">
                                {formatBytes(attachment.size)} · {attachment.user.name} ·{' '}
                                {formatDateTime(attachment.created_at, timezone)}
                            </span>
                            {attachment.can_delete && (
                                <button
                                    type="button"
                                    className="ml-auto text-xs text-red-600 hover:underline"
                                    onClick={() => destroy(attachment)}
                                >
                                    Delete
                                </button>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            {writable && (
                <form onSubmit={submit} className="flex flex-wrap items-center gap-2">
                    <input
                        key={inputKey}
                        type="file"
                        aria-label="File"
                        required
                        className="text-sm file:mr-2 file:rounded-md file:border file:border-zinc-300 file:bg-white file:px-2 file:py-1 file:text-sm"
                        onChange={(event) => form.setData('file', event.target.files?.[0] ?? null)}
                    />
                    <Button type="submit" variant="secondary" disabled={form.processing || form.data.file === null}>
                        Upload
                    </Button>
                    {form.progress && <span className="text-xs text-zinc-500">{form.progress.percentage}%</span>}
                    <p className="w-full text-xs text-zinc-500">Up to 10 MB.</p>
                    <InputError message={form.errors.file} />
                </form>
            )}
        </Card>
    );
}

function ActivityList({ activities, columnName }: { activities: Activity[]; columnName: (id: unknown) => string }) {
    const timezone = useTimezone();

    return (
        <ol className="flex flex-col gap-2">
            {activities.map((activity) => (
                <li key={activity.id} className="text-sm">
                    <span className="font-medium">{activity.user?.name ?? 'System'}</span>{' '}
                    <span className="text-zinc-600">{describeActivity(activity, columnName)}</span>
                    <span className="ml-2 text-xs text-zinc-400">{formatDateTime(activity.created_at, timezone)}</span>
                </li>
            ))}
        </ol>
    );
}
