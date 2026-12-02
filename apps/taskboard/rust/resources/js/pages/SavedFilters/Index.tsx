import { Link, router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Button, Field, TextInput } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import TaskFilterFields from '../../components/TaskFilterFields';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { compactFilters, filtersQuery } from '../../lib/format';
import type { Project, SavedFilter, TaskFilters } from '../../types';

interface Props {
    project: Project;
    saved_filters: SavedFilter[];
}

export default function SavedFiltersIndex({ project, saved_filters }: Props) {
    const [filters, setFilters] = useState<TaskFilters>({ status: 'open' });
    const form = useForm({ name: '', filters: {} as Record<string, string> });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform((data) => ({ ...data, filters: compactFilters(filters) }));
        form.post(`/projects/${project.id}/saved-filters`, {
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                setFilters({ status: 'open' });
            },
        });
    };

    const destroy = (saved: SavedFilter) => {
        if (confirm(`Delete the saved filter "${saved.name}"?`)) {
            router.delete(`/saved-filters/${saved.id}`, { preserveScroll: true });
        }
    };

    return (
        <AppLayout title={`Saved filters - ${project.name}`}>
            <ProjectNav project={project} current="saved-filters" />
            <PageHeader title="Saved filters" subtitle="Only you can see your saved filters." />
            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    {saved_filters.length === 0 ? (
                        <EmptyState>No saved filters yet.</EmptyState>
                    ) : (
                        <Table head={['Name', 'Filters', '']}>
                            {saved_filters.map((saved) => {
                                const entries = Object.entries(compactFilters(saved.filters));
                                return (
                                    <tr key={saved.id}>
                                        <Td>
                                            <Link
                                                href={`/projects/${project.id}/tasks${filtersQuery(saved.filters)}`}
                                                className="font-medium hover:underline"
                                            >
                                                {saved.name}
                                            </Link>
                                        </Td>
                                        <Td className="text-xs text-zinc-500">
                                            {entries.length === 0
                                                ? 'All open tasks'
                                                : entries.map(([key, value]) => `${key}: ${value}`).join(', ')}
                                        </Td>
                                        <Td className="text-right">
                                            <Button variant="danger" size="sm" onClick={() => destroy(saved)}>
                                                Delete
                                            </Button>
                                        </Td>
                                    </tr>
                                );
                            })}
                        </Table>
                    )}
                </Card>
                <Card title="New saved filter">
                    <form onSubmit={submit} className="flex flex-col gap-3">
                        <Field label="Name" htmlFor="name" error={form.errors.name}>
                            <TextInput
                                id="name"
                                required
                                maxLength={50}
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                            />
                        </Field>
                        <TaskFilterFields value={filters} onChange={setFilters} members={[]} labels={[]} />
                        {form.errors.filters && <p className="text-xs text-red-600">{form.errors.filters}</p>}
                        <p className="text-xs text-zinc-500">
                            To filter by a specific person or label, filter the task list and save it from there.
                        </p>
                        <Button type="submit" disabled={form.processing}>
                            Save filter
                        </Button>
                    </form>
                </Card>
            </div>
        </AppLayout>
    );
}
