import { Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, buttonClass, Field, Select, TextArea, TextInput, numberOrNull } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { Project, UserRef, Visibility } from '../../types';

interface Props {
    project: Project;
    members: UserRef[];
}

export default function ProjectsEdit({ project, members }: Props) {
    const form = useForm({
        name: project.name,
        description: project.description,
        visibility: project.visibility,
        lead_id: project.lead_id,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/projects/${project.id}`);
    };

    const destroy = () => {
        if (confirm(`Delete ${project.name} and all of its tasks? This cannot be undone.`)) {
            router.delete(`/projects/${project.id}`);
        }
    };

    return (
        <AppLayout title={`Edit ${project.name}`}>
            <ProjectNav project={project} current="board" />
            <PageHeader
                title="Edit project"
                subtitle={`Key: ${project.key} (cannot be changed)`}
                actions={
                    <Button variant="danger" onClick={destroy}>
                        Delete project
                    </Button>
                }
            />
            <Card className="max-w-2xl">
                <form onSubmit={submit} className="grid gap-4 sm:grid-cols-2">
                    <Field label="Name" htmlFor="name" error={form.errors.name} className="sm:col-span-2">
                        <TextInput
                            id="name"
                            required
                            maxLength={100}
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                    </Field>
                    <Field
                        label="Description"
                        htmlFor="description"
                        error={form.errors.description}
                        className="sm:col-span-2"
                    >
                        <TextArea
                            id="description"
                            maxLength={5000}
                            value={form.data.description ?? ''}
                            onChange={(event) => form.setData('description', event.target.value || null)}
                        />
                    </Field>
                    <Field label="Visibility" htmlFor="visibility" error={form.errors.visibility}>
                        <Select
                            id="visibility"
                            value={form.data.visibility}
                            onChange={(event) => form.setData('visibility', event.target.value as Visibility)}
                        >
                            <option value="organization">Everyone in the organization</option>
                            <option value="private">Private (project members only)</option>
                        </Select>
                    </Field>
                    <Field label="Lead" htmlFor="lead_id" error={form.errors.lead_id}>
                        <Select
                            id="lead_id"
                            value={form.data.lead_id ?? ''}
                            onChange={(event) => form.setData('lead_id', numberOrNull(event.target.value))}
                        >
                            <option value="">No lead</option>
                            {members.map((member) => (
                                <option key={member.id} value={member.id}>
                                    {member.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <div className="flex gap-2 sm:col-span-2">
                        <Button type="submit" disabled={form.processing}>
                            Save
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
