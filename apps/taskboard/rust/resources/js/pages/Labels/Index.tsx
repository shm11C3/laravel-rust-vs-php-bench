import { router, useForm, type InertiaFormProps } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { LabelChip } from '../../components/badges';
import { Button, InputError, TextInput } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { LabelRef, Project } from '../../types';

type Label = LabelRef & { tasks_count: number };

interface Props {
    project: Project;
    labels: Label[];
}

interface LabelData {
    name: string;
    color: string;
}

export default function LabelsIndex({ project, labels }: Props) {
    const writable = !project.archived_at;
    const form = useForm<LabelData>({ name: '', color: '#3b82f6' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/projects/${project.id}/labels`, { preserveScroll: true, onSuccess: () => form.reset('name') });
    };

    return (
        <AppLayout title={`Labels - ${project.name}`}>
            <ProjectNav project={project} current="labels" />
            <PageHeader title="Labels" />
            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    {labels.length === 0 ? (
                        <EmptyState>No labels yet.</EmptyState>
                    ) : (
                        <Table head={['Label', 'Color', 'Tasks', '']}>
                            {labels.map((label) => (
                                <LabelRow key={label.id} label={label} writable={writable} />
                            ))}
                        </Table>
                    )}
                </Card>
                {writable && (
                    <Card title="New label">
                        <form onSubmit={submit} className="flex flex-col gap-3">
                            <LabelFields form={form} />
                            <Button type="submit" disabled={form.processing}>
                                Create label
                            </Button>
                        </form>
                    </Card>
                )}
            </div>
        </AppLayout>
    );
}

function LabelRow({ label, writable }: { label: Label; writable: boolean }) {
    const [editing, setEditing] = useState(false);
    const form = useForm<LabelData>({ name: label.name, color: label.color });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/labels/${label.id}`, { preserveScroll: true, onSuccess: () => setEditing(false) });
    };

    const destroy = () => {
        if (confirm(`Delete the label "${label.name}"? It will be removed from ${label.tasks_count} tasks.`)) {
            router.delete(`/labels/${label.id}`, { preserveScroll: true });
        }
    };

    if (editing) {
        return (
            <tr>
                <Td className="py-3" colSpan={4}>
                    <form onSubmit={submit} className="flex flex-wrap items-start gap-3">
                        <LabelFields form={form} />
                        <Button type="submit" size="sm" disabled={form.processing}>
                            Save
                        </Button>
                        <Button variant="ghost" size="sm" onClick={() => setEditing(false)}>
                            Cancel
                        </Button>
                    </form>
                </Td>
            </tr>
        );
    }

    return (
        <tr>
            <Td>
                <LabelChip label={label} />
            </Td>
            <Td className="font-mono text-xs text-zinc-500">{label.color}</Td>
            <Td>{label.tasks_count}</Td>
            <Td className="text-right whitespace-nowrap">
                {writable && (
                    <span className="inline-flex gap-1">
                        <Button variant="ghost" size="sm" onClick={() => setEditing(true)}>
                            Edit
                        </Button>
                        <Button variant="danger" size="sm" onClick={destroy}>
                            Delete
                        </Button>
                    </span>
                )}
            </Td>
        </tr>
    );
}

function LabelFields({ form }: { form: InertiaFormProps<LabelData> }) {
    return (
        <>
            <div className="min-w-40 flex-1">
                <TextInput
                    aria-label="Label name"
                    placeholder="Name"
                    required
                    maxLength={30}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
                <InputError message={form.errors.name} />
            </div>
            <div>
                <div className="flex items-center gap-2">
                    <input
                        type="color"
                        aria-label="Label color"
                        className="h-8 w-10 cursor-pointer rounded border border-zinc-300"
                        value={/^#[0-9A-Fa-f]{6}$/.test(form.data.color) ? form.data.color : '#000000'}
                        onChange={(event) => form.setData('color', event.target.value)}
                    />
                    <TextInput
                        aria-label="Label color hex"
                        className="w-28 font-mono"
                        required
                        pattern="#[0-9A-Fa-f]{6}"
                        value={form.data.color}
                        onChange={(event) => form.setData('color', event.target.value)}
                    />
                </div>
                <InputError message={form.errors.color} />
            </div>
        </>
    );
}
