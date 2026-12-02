import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Button, TextInput } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import TaskList from '../../components/TaskList';
import { Card, EmptyState, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { OrganizationRef, ProjectSummaryRef, SearchComment, TaskSummary } from '../../types';

interface Props {
    organization: OrganizationRef;
    q: string | null;
    tasks: (TaskSummary & { project: ProjectSummaryRef })[];
    projects: ProjectSummaryRef[];
    comments: SearchComment[];
}

export default function SearchIndex({ organization, q, tasks, projects, comments }: Props) {
    const timezone = useTimezone();
    const [query, setQuery] = useState(q ?? '');
    const searched = (q ?? '').trim().length >= 2;

    const submit = (event: FormEvent) => {
        event.preventDefault();
        const trimmed = query.trim();
        router.get(`/organizations/${organization.id}/search`, trimmed ? { q: trimmed } : {}, { preserveState: true });
    };

    return (
        <AppLayout title={`Search - ${organization.name}`}>
            <OrganizationNav organization={organization} current="search" />
            <PageHeader title="Search" subtitle="Tasks, projects and comments in projects you can see." />
            <Card className="mb-6">
                <form onSubmit={submit} role="search" className="flex gap-2">
                    <TextInput
                        type="search"
                        aria-label="Search"
                        placeholder="Search by title, description, task key (WEB-12) or comment"
                        minLength={2}
                        maxLength={100}
                        autoFocus
                        value={query}
                        onChange={(event) => setQuery(event.target.value)}
                    />
                    <Button type="submit">Search</Button>
                </form>
                <p className="mt-2 text-xs text-zinc-500">Enter 2 to 100 characters. Matching ignores case.</p>
            </Card>

            {searched && (
                <div className="grid gap-6 lg:grid-cols-3">
                    <Card title={`Tasks (${tasks.length})`} className="lg:col-span-2">
                        <TaskList tasks={tasks} showProject empty="No matching tasks." />
                    </Card>
                    <Card title={`Projects (${projects.length})`}>
                        {projects.length === 0 ? (
                            <EmptyState>No matching projects.</EmptyState>
                        ) : (
                            <ul className="divide-y divide-zinc-100">
                                {projects.map((project) => (
                                    <li key={project.id} className="flex items-center gap-3 py-2 text-sm">
                                        <span className="w-14 font-mono text-xs text-zinc-500">{project.key}</span>
                                        <Link href={`/projects/${project.id}`} className="font-medium hover:underline">
                                            {project.name}
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                    <Card title={`Comments (${comments.length})`} className="lg:col-span-3">
                        {comments.length === 0 ? (
                            <EmptyState>No matching comments.</EmptyState>
                        ) : (
                            <ul className="divide-y divide-zinc-100">
                                {comments.map((comment) => (
                                    <li key={comment.id} className="py-2 text-sm">
                                        <div className="mb-1 flex flex-wrap items-center gap-2 text-xs text-zinc-500">
                                            <Link
                                                href={`/tasks/${comment.task.id}`}
                                                className="font-medium text-zinc-800 hover:underline"
                                            >
                                                <span className="font-mono">{comment.task.key}</span>{' '}
                                                {comment.task.title}
                                            </Link>
                                            <span>
                                                {comment.user.name} · {formatDateTime(comment.created_at, timezone)}
                                            </span>
                                        </div>
                                        <p className="text-zinc-700">
                                            <Highlighted text={comment.excerpt} term={q ?? ''} />
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                </div>
            )}
        </AppLayout>
    );
}

function Highlighted({ text, term }: { text: string; term: string }) {
    const needle = term.trim().toLowerCase();
    const at = needle ? text.toLowerCase().indexOf(needle) : -1;
    if (at < 0) return <>{text}</>;

    return (
        <>
            {text.slice(0, at)}
            <mark className="rounded bg-amber-100 px-0.5">{text.slice(at, at + needle.length)}</mark>
            {text.slice(at + needle.length)}
        </>
    );
}
