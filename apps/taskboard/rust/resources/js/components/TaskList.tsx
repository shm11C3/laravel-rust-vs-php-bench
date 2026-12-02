import { Link } from '@inertiajs/react';

import { isOverdue, todayIn } from '../lib/format';
import { useTimezone } from '../lib/shared';
import type { TaskSummary } from '../types';
import { Badge, Labels, PriorityBadge } from './badges';
import { EmptyState } from './ui';

type Task = TaskSummary & { project?: { id: number; key: string; name: string } };

interface Props {
    tasks: Task[];
    empty?: string;
    showProject?: boolean;
}

export default function TaskList({ tasks, empty = 'No tasks.', showProject = false }: Props) {
    const today = todayIn(useTimezone());

    if (tasks.length === 0) return <EmptyState>{empty}</EmptyState>;

    return (
        <ul className="divide-y divide-zinc-100">
            {tasks.map((task) => (
                <li key={task.id} className="flex flex-wrap items-center gap-x-3 gap-y-1 py-2 text-sm">
                    <span className="w-20 shrink-0 font-mono text-xs text-zinc-500">{task.key}</span>
                    <Link
                        href={`/tasks/${task.id}`}
                        className={`min-w-0 flex-1 truncate font-medium hover:underline ${
                            task.completed_at ? 'text-zinc-400 line-through' : 'text-zinc-900'
                        }`}
                    >
                        {task.title}
                    </Link>
                    {showProject && task.project && (
                        <Link href={`/projects/${task.project.id}`} className="text-xs text-zinc-500 hover:underline">
                            {task.project.name}
                        </Link>
                    )}
                    <PriorityBadge priority={task.priority} />
                    <Labels labels={task.labels} />
                    {task.completed_at && <Badge tone="green">Done</Badge>}
                    {task.due_on && (
                        <span
                            className={`text-xs ${isOverdue(task.due_on, task.completed_at, today) ? 'font-medium text-red-600' : 'text-zinc-500'}`}
                        >
                            Due {task.due_on}
                        </span>
                    )}
                    <span className="w-28 truncate text-right text-xs text-zinc-500">
                        {task.assignee?.name ?? 'Unassigned'}
                    </span>
                </li>
            ))}
        </ul>
    );
}
