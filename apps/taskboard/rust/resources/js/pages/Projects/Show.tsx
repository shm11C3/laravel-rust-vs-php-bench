import { Link, router, useForm, usePage, type InertiaFormProps } from '@inertiajs/react';
import { useState, type DragEvent, type FormEvent } from 'react';

import { Badge, Labels, PriorityBadge } from '../../components/badges';
import {
    Button,
    buttonClass,
    Checkbox,
    Field,
    InputError,
    Select,
    TextInput,
    numberOrNull,
} from '../../components/form';
import { ProjectNav } from '../../components/nav';
import AppLayout from '../../layouts/AppLayout';
import { isOverdue, todayIn } from '../../lib/format';
import { firstError, useTimezone } from '../../lib/shared';
import type { LabelRef, OrganizationRef, Project, TaskSummary, UserRef } from '../../types';

interface BoardColumn {
    id: number;
    name: string;
    position: number;
    wip_limit: number | null;
    is_done: boolean;
    tasks: TaskSummary[];
}

interface Props {
    project: Project & { organization: OrganizationRef };
    columns: BoardColumn[];
    labels: LabelRef[];
    members: UserRef[];
    can: { update: boolean; manage: boolean };
}

interface Move {
    taskId: number;
    columnId: number;
    position: number | null;
}

export default function ProjectsShow({ project, columns, members, can }: Props) {
    const archived = project.archived_at !== null;
    const writable = can.update && !archived;
    const manageable = can.manage && !archived;
    const { errors } = usePage().props;
    const [moveError, setMoveError] = useState<string | null>(null);
    const [dragging, setDragging] = useState<number | null>(null);
    const boardError = moveError ?? firstError(errors.column) ?? firstError(errors.plan);

    const move = ({ taskId, columnId, position }: Move) => {
        setMoveError(null);
        router.post(
            `/tasks/${taskId}/move`,
            { column_id: columnId, position },
            {
                preserveScroll: true,
                onError: (moveErrors) =>
                    setMoveError(firstError(moveErrors.column_id) ?? firstError(moveErrors.position) ?? null),
            },
        );
    };

    const archive = () => {
        if (archived) router.delete(`/projects/${project.id}/archive`);
        else if (confirm(`Archive ${project.name}? It becomes read-only.`))
            router.post(`/projects/${project.id}/archive`);
    };

    return (
        <AppLayout title={project.name}>
            <ProjectNav project={project} current="board" />
            <div className="mb-4 flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <h1 className="text-xl font-semibold">{project.name}</h1>
                    <p className="text-sm text-zinc-500">
                        {project.organization.name} · {project.visibility === 'private' ? 'Private' : 'Organization'}
                    </p>
                    {project.description && (
                        <p className="mt-1 max-w-3xl text-sm whitespace-pre-line text-zinc-600">
                            {project.description}
                        </p>
                    )}
                </div>
                <div className="flex flex-wrap gap-2">
                    {writable && (
                        <Link href={`/projects/${project.id}/tasks/create`} className={buttonClass()}>
                            New task
                        </Link>
                    )}
                    {manageable && (
                        <Link href={`/projects/${project.id}/edit`} className={buttonClass('secondary')}>
                            Edit
                        </Link>
                    )}
                    {can.manage && (
                        <Button variant="secondary" onClick={archive}>
                            {archived ? 'Unarchive' : 'Archive'}
                        </Button>
                    )}
                </div>
            </div>

            {archived && (
                <div className="mb-4 rounded-md border border-amber-200 bg-amber-50 px-4 py-2 text-sm text-amber-800">
                    This project is archived and read-only.
                </div>
            )}
            {boardError && (
                <div className="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-2 text-sm text-red-700">
                    {boardError}
                </div>
            )}

            <div className="flex items-start gap-4 overflow-x-auto pb-4">
                {columns.map((column, index) => (
                    <BoardColumnView
                        key={column.id}
                        projectId={project.id}
                        column={column}
                        index={index}
                        columns={columns}
                        members={members}
                        writable={writable}
                        manageable={manageable}
                        dragging={dragging}
                        setDragging={setDragging}
                        onMove={move}
                    />
                ))}
                {manageable && <NewColumnForm projectId={project.id} />}
            </div>
        </AppLayout>
    );
}

interface ColumnViewProps {
    projectId: number;
    column: BoardColumn;
    index: number;
    columns: BoardColumn[];
    members: UserRef[];
    writable: boolean;
    manageable: boolean;
    dragging: number | null;
    setDragging: (taskId: number | null) => void;
    onMove: (move: Move) => void;
}

function BoardColumnView({
    projectId,
    column,
    index,
    columns,
    members,
    writable,
    manageable,
    dragging,
    setDragging,
    onMove,
}: ColumnViewProps) {
    const [editing, setEditing] = useState(false);
    const [dropTarget, setDropTarget] = useState(false);
    const openCount = column.tasks.filter((task) => task.completed_at === null).length;
    const full = column.wip_limit !== null && openCount >= column.wip_limit;

    const allowDrop = (event: DragEvent) => {
        if (!writable || dragging === null) return;
        event.preventDefault();
        setDropTarget(true);
    };

    /** Drops before the task at `beforeIndex`, or at the end of the column when it is null. */
    const drop = (event: DragEvent, beforeIndex: number | null) => {
        event.preventDefault();
        event.stopPropagation();
        setDropTarget(false);
        setDragging(null);
        const taskId = Number(event.dataTransfer.getData('text/plain'));
        if (!taskId) return;

        const from = column.tasks.findIndex((task) => task.id === taskId);
        let position = beforeIndex;
        if (from !== -1 && position !== null && from < position) position -= 1;
        if (from !== -1 && (position ?? column.tasks.length - 1) === from) return;
        onMove({ taskId, columnId: column.id, position });
    };

    const reposition = (position: number) => {
        router.put(`/columns/${column.id}/position`, { position }, { preserveScroll: true });
    };

    const destroy = () => {
        if (confirm(`Delete the column "${column.name}"?`)) {
            router.delete(`/columns/${column.id}`, { preserveScroll: true });
        }
    };

    return (
        <section
            className={`flex w-72 shrink-0 flex-col rounded-lg border bg-zinc-100/70 ${
                dropTarget ? 'border-zinc-500' : 'border-zinc-200'
            }`}
            onDragOver={allowDrop}
            onDragLeave={() => setDropTarget(false)}
            onDrop={(event) => drop(event, null)}
        >
            <header className="flex items-center gap-2 px-3 pt-3 pb-2">
                <h2 className="min-w-0 flex-1 truncate text-sm font-semibold">{column.name}</h2>
                {column.is_done && <Badge tone="green">Done</Badge>}
                <span
                    className={`text-xs ${full ? 'font-semibold text-red-600' : 'text-zinc-500'}`}
                    title={column.wip_limit !== null ? 'Open tasks / WIP limit' : 'Tasks'}
                >
                    {column.wip_limit !== null ? `${openCount}/${column.wip_limit} WIP` : column.tasks.length}
                </span>
            </header>

            {manageable && (
                <div className="flex gap-1 px-3 pb-2">
                    <Button variant="ghost" size="sm" onClick={() => setEditing(!editing)}>
                        {editing ? 'Close' : 'Edit'}
                    </Button>
                    <Button
                        variant="ghost"
                        size="sm"
                        disabled={index === 0}
                        aria-label="Move column left"
                        onClick={() => reposition(index - 1)}
                    >
                        ←
                    </Button>
                    <Button
                        variant="ghost"
                        size="sm"
                        disabled={index === columns.length - 1}
                        aria-label="Move column right"
                        onClick={() => reposition(index + 1)}
                    >
                        →
                    </Button>
                    <Button variant="ghost" size="sm" className="ml-auto text-red-600" onClick={destroy}>
                        Delete
                    </Button>
                </div>
            )}
            {editing && <EditColumnForm column={column} onDone={() => setEditing(false)} />}

            <ol className="flex min-h-12 flex-col gap-2 px-2 pb-2">
                {column.tasks.map((task, taskIndex) => (
                    <li
                        key={task.id}
                        draggable={writable}
                        onDragStart={(event) => {
                            event.dataTransfer.setData('text/plain', String(task.id));
                            event.dataTransfer.effectAllowed = 'move';
                            setDragging(task.id);
                        }}
                        onDragEnd={() => setDragging(null)}
                        onDragOver={allowDrop}
                        onDrop={(event) => drop(event, taskIndex)}
                        className={dragging === task.id ? 'opacity-40' : ''}
                    >
                        <TaskCard task={task} columns={columns} column={column} writable={writable} onMove={onMove} />
                    </li>
                ))}
            </ol>

            {writable && <QuickAddTask projectId={projectId} columnId={column.id} members={members} />}
        </section>
    );
}

interface TaskCardProps {
    task: TaskSummary;
    column: BoardColumn;
    columns: BoardColumn[];
    writable: boolean;
    onMove: (move: Move) => void;
}

function TaskCard({ task, column, columns, writable, onMove }: TaskCardProps) {
    const today = todayIn(useTimezone());

    return (
        <article
            className={`rounded-md border border-zinc-200 bg-white p-2.5 text-sm shadow-xs ${writable ? 'cursor-grab' : ''}`}
        >
            <div className="mb-1 flex items-center justify-between gap-2">
                <span className="font-mono text-xs text-zinc-500">{task.key}</span>
                <PriorityBadge priority={task.priority} />
            </div>
            <Link
                href={`/tasks/${task.id}`}
                className={`block font-medium hover:underline ${task.completed_at ? 'text-zinc-400 line-through' : ''}`}
            >
                {task.title}
            </Link>
            {task.labels.length > 0 && (
                <div className="mt-1.5">
                    <Labels labels={task.labels} />
                </div>
            )}
            <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-zinc-500">
                <span>{task.assignee?.name ?? 'Unassigned'}</span>
                {task.due_on && (
                    <span
                        className={isOverdue(task.due_on, task.completed_at, today) ? 'font-medium text-red-600' : ''}
                    >
                        Due {task.due_on}
                    </span>
                )}
                {task.subtasks_count > 0 && <span>{task.subtasks_count} subtasks</span>}
                {task.comments_count > 0 && <span>{task.comments_count} comments</span>}
            </div>
            {writable && (
                <Select
                    aria-label={`Move ${task.key} to column`}
                    className="mt-2 py-1 text-xs"
                    value={column.id}
                    onChange={(event) =>
                        onMove({ taskId: task.id, columnId: Number(event.target.value), position: null })
                    }
                >
                    {columns.map((option) => (
                        <option key={option.id} value={option.id}>
                            {option.id === column.id ? `In ${option.name}` : `Move to ${option.name}`}
                        </option>
                    ))}
                </Select>
            )}
        </article>
    );
}

function QuickAddTask({ projectId, columnId, members }: { projectId: number; columnId: number; members: UserRef[] }) {
    const [open, setOpen] = useState(false);
    const form = useForm({ title: '', column_id: columnId, assignee_id: null as number | null });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/projects/${projectId}/tasks`, { preserveScroll: true });
    };

    if (!open) {
        return (
            <button
                type="button"
                className="mx-2 mb-2 rounded-md px-2 py-1.5 text-left text-sm text-zinc-500 hover:bg-zinc-200/70"
                onClick={() => setOpen(true)}
            >
                + Add task
            </button>
        );
    }

    return (
        <form onSubmit={submit} className="flex flex-col gap-2 px-2 pb-2">
            <TextInput
                aria-label="Task title"
                placeholder="Task title"
                required
                maxLength={200}
                autoFocus
                value={form.data.title}
                onChange={(event) => form.setData('title', event.target.value)}
            />
            <InputError message={form.errors.title} />
            <Select
                aria-label="Assignee"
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
            <InputError message={form.errors.assignee_id} />
            <InputError message={form.errors.column_id} />
            <div className="flex gap-2">
                <Button type="submit" size="sm" disabled={form.processing}>
                    Add
                </Button>
                <Button variant="ghost" size="sm" onClick={() => setOpen(false)}>
                    Cancel
                </Button>
            </div>
        </form>
    );
}

interface ColumnData {
    name: string;
    wip_limit: number | null;
    is_done: boolean;
}

function EditColumnForm({ column, onDone }: { column: BoardColumn; onDone: () => void }) {
    const form = useForm<ColumnData>({ name: column.name, wip_limit: column.wip_limit, is_done: column.is_done });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/columns/${column.id}`, { preserveScroll: true, onSuccess: onDone });
    };

    return (
        <form onSubmit={submit} className="mx-2 mb-2 flex flex-col gap-2 rounded-md bg-white p-2">
            <ColumnFields form={form} />
            <Button type="submit" size="sm" disabled={form.processing}>
                Save column
            </Button>
        </form>
    );
}

function NewColumnForm({ projectId }: { projectId: number }) {
    const form = useForm<ColumnData>({ name: '', wip_limit: null, is_done: false });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/projects/${projectId}/columns`, { preserveScroll: true, onSuccess: () => form.reset() });
    };

    return (
        <form
            onSubmit={submit}
            className="flex w-64 shrink-0 flex-col gap-2 rounded-lg border border-dashed border-zinc-300 p-3"
        >
            <h2 className="text-sm font-semibold text-zinc-700">Add column</h2>
            <ColumnFields form={form} />
            <Button type="submit" size="sm" disabled={form.processing}>
                Add column
            </Button>
        </form>
    );
}

function ColumnFields({ form }: { form: InertiaFormProps<ColumnData> }) {
    return (
        <>
            <Field label="Name" error={form.errors.name}>
                <TextInput
                    required
                    maxLength={50}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </Field>
            <Field label="WIP limit" error={form.errors.wip_limit}>
                <TextInput
                    type="number"
                    min={1}
                    max={999}
                    placeholder="No limit"
                    value={form.data.wip_limit ?? ''}
                    onChange={(event) => form.setData('wip_limit', numberOrNull(event.target.value))}
                />
            </Field>
            <Checkbox
                label="Marks tasks as done"
                checked={form.data.is_done}
                onChange={(event) => form.setData('is_done', event.target.checked)}
            />
            <InputError message={form.errors.is_done} />
        </>
    );
}
