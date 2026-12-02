import { Link, router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Button, buttonClass, Field, InputError, Select, TextInput } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import TaskFilterFields from '../../components/TaskFilterFields';
import TaskList from '../../components/TaskList';
import { Card, PageHeader, Pagination } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { compactFilters, filtersQuery, filtersToQuery } from '../../lib/format';
import type {
    CustomFieldRef,
    LabelRef,
    Paginated,
    Project,
    SavedFilter,
    TaskFilters,
    TaskStatus,
    TaskSummary,
    UserRef,
} from '../../types';

interface Props {
    project: Project;
    tasks: Paginated<TaskSummary>;
    filters: TaskFilters;
    members: UserRef[];
    labels: LabelRef[];
    saved_filters: SavedFilter[];
    custom_fields?: CustomFieldRef[];
}

export default function TasksIndex(props: Props) {
    const { project, tasks, filters, members, labels, saved_filters, custom_fields = [] } = props;
    const base = `/projects/${project.id}/tasks`;
    const [draft, setDraft] = useState<TaskFilters>(() => compactFilters(filters));
    const saveForm = useForm({ name: '', filters: {} as Record<string, string> });
    const exportForm = useForm({ status: 'all' as TaskStatus });
    const importForm = useForm<{ file: File | null }>({ file: null });
    const [importKey, setImportKey] = useState(0);
    const applied = compactFilters(filters);

    const apply = (event: FormEvent) => {
        event.preventDefault();
        router.get(base, filtersToQuery(draft), { preserveState: true, preserveScroll: true });
    };

    const clear = () => {
        setDraft({});
        router.get(base);
    };

    const saveFilter = (event: FormEvent) => {
        event.preventDefault();
        saveForm.transform((data) => ({ ...data, filters: applied }));
        saveForm.post(`/projects/${project.id}/saved-filters`, { preserveScroll: true });
    };

    const requestExport = (event: FormEvent) => {
        event.preventDefault();
        exportForm.post(`/projects/${project.id}/exports`, { preserveScroll: true });
    };

    const requestImport = (event: FormEvent) => {
        event.preventDefault();
        importForm.post(`/projects/${project.id}/imports`, {
            preserveScroll: true,
            forceFormData: true,
            onSuccess: () => {
                importForm.reset();
                setImportKey((key) => key + 1);
            },
        });
    };

    return (
        <AppLayout title={`Tasks - ${project.name}`}>
            <ProjectNav project={project} current="tasks" />
            <PageHeader
                title="Tasks"
                subtitle={`${tasks.total} ${tasks.total === 1 ? 'task' : 'tasks'}`}
                actions={
                    !project.archived_at && (
                        <Link href={`${base}/create`} className={buttonClass()}>
                            New task
                        </Link>
                    )
                }
            />

            <Card className="mb-6">
                <form onSubmit={apply} className="flex flex-wrap items-end gap-3">
                    <TaskFilterFields
                        value={draft}
                        onChange={setDraft}
                        members={members}
                        labels={labels}
                        customFields={custom_fields}
                    />
                    <div className="flex gap-2">
                        <Button type="submit">Filter</Button>
                        <Button variant="ghost" onClick={clear}>
                            Clear
                        </Button>
                    </div>
                </form>
                {saved_filters.length > 0 && (
                    <div className="mt-3 flex flex-wrap items-center gap-2 text-sm">
                        <span className="text-xs text-zinc-500">Saved:</span>
                        {saved_filters.map((saved) => (
                            <Link
                                key={saved.id}
                                href={`${base}${filtersQuery(saved.filters)}`}
                                onSuccess={() => setDraft(compactFilters(saved.filters))}
                                className="rounded-full border border-zinc-200 px-2.5 py-0.5 text-xs hover:bg-zinc-100"
                            >
                                {saved.name}
                            </Link>
                        ))}
                    </div>
                )}
            </Card>

            <div className="grid gap-6 lg:grid-cols-4">
                <Card className="lg:col-span-3">
                    <TaskList tasks={tasks.data} empty="No tasks match these filters." />
                    <Pagination links={tasks.links} />
                </Card>
                <div className="flex flex-col gap-6">
                    <Card title="Save current filter">
                        <form onSubmit={saveFilter} className="flex flex-col gap-3">
                            <Field label="Name" htmlFor="saved-filter-name" error={saveForm.errors.name}>
                                <TextInput
                                    id="saved-filter-name"
                                    required
                                    maxLength={50}
                                    value={saveForm.data.name}
                                    onChange={(event) => saveForm.setData('name', event.target.value)}
                                />
                            </Field>
                            {saveForm.errors.filters && (
                                <p className="text-xs text-red-600">{saveForm.errors.filters}</p>
                            )}
                            <Button type="submit" variant="secondary" disabled={saveForm.processing}>
                                Save filter
                            </Button>
                        </form>
                    </Card>
                    <Card title="Export CSV">
                        <form onSubmit={requestExport} className="flex flex-col gap-3">
                            <Field label="Tasks" htmlFor="export-status" error={exportForm.errors.status}>
                                <Select
                                    id="export-status"
                                    value={exportForm.data.status}
                                    onChange={(event) => exportForm.setData('status', event.target.value as TaskStatus)}
                                >
                                    <option value="all">All</option>
                                    <option value="open">Open</option>
                                    <option value="done">Done</option>
                                </Select>
                            </Field>
                            <Button type="submit" variant="secondary" disabled={exportForm.processing}>
                                Email me a CSV
                            </Button>
                        </form>
                    </Card>
                    {!project.archived_at && (
                        <Card title="Import CSV">
                            <form onSubmit={requestImport} className="flex flex-col gap-3">
                                <input
                                    key={importKey}
                                    type="file"
                                    accept=".csv,.txt,text/csv,text/plain"
                                    aria-label="CSV file"
                                    required
                                    className="text-sm file:mr-2 file:rounded-md file:border file:border-zinc-300 file:bg-white file:px-2 file:py-1 file:text-sm"
                                    onChange={(event) => importForm.setData('file', event.target.files?.[0] ?? null)}
                                />
                                <p className="text-xs text-zinc-500">
                                    Up to 2 MB. The first row names the columns: title (required), description,
                                    priority, assignee_email, due_on, estimate_minutes, labels (separated by ;). We
                                    email you the result.
                                </p>
                                <InputError message={importForm.errors.file} />
                                <Button
                                    type="submit"
                                    variant="secondary"
                                    disabled={importForm.processing || importForm.data.file === null}
                                >
                                    Import tasks
                                </Button>
                            </form>
                        </Card>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
