import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, buttonClass, Field, Select, TextArea, TextInput, numberOrNull } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, ErrorBanner, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { OrganizationRef, UserRef, Visibility } from '../../types';

interface Props {
    organization: OrganizationRef;
    members: UserRef[];
}

export default function ProjectsCreate({ organization, members }: Props) {
    const form = useForm({
        key: '',
        name: '',
        description: null as string | null,
        visibility: 'organization' as Visibility,
        lead_id: null as number | null,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/organizations/${organization.id}/projects`);
    };

    return (
        <AppLayout title="New project">
            <OrganizationNav organization={organization} current="projects" />
            <PageHeader title="New project" />
            <ErrorBanner message={(form.errors as Record<string, string | undefined>).plan} />
            <Card className="max-w-2xl">
                <form onSubmit={submit} className="grid gap-4 sm:grid-cols-4">
                    <Field label="Key" htmlFor="key" error={form.errors.key} hint="2-6 letters, e.g. WEB">
                        <TextInput
                            id="key"
                            required
                            maxLength={6}
                            className="font-mono uppercase"
                            value={form.data.key}
                            onChange={(event) => form.setData('key', event.target.value.toUpperCase())}
                        />
                    </Field>
                    <Field label="Name" htmlFor="name" error={form.errors.name} className="sm:col-span-3">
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
                        className="sm:col-span-4"
                    >
                        <TextArea
                            id="description"
                            maxLength={5000}
                            value={form.data.description ?? ''}
                            onChange={(event) => form.setData('description', event.target.value || null)}
                        />
                    </Field>
                    <Field
                        label="Visibility"
                        htmlFor="visibility"
                        error={form.errors.visibility}
                        className="sm:col-span-2"
                    >
                        <Select
                            id="visibility"
                            value={form.data.visibility}
                            onChange={(event) => form.setData('visibility', event.target.value as Visibility)}
                        >
                            <option value="organization">Everyone in the organization</option>
                            <option value="private">Private (project members only)</option>
                        </Select>
                    </Field>
                    <Field label="Lead" htmlFor="lead_id" error={form.errors.lead_id} className="sm:col-span-2">
                        <Select
                            id="lead_id"
                            value={form.data.lead_id ?? ''}
                            onChange={(event) => form.setData('lead_id', numberOrNull(event.target.value))}
                        >
                            <option value="">Me</option>
                            {members.map((member) => (
                                <option key={member.id} value={member.id}>
                                    {member.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <div className="flex gap-2 sm:col-span-4">
                        <Button type="submit" disabled={form.processing}>
                            Create project
                        </Button>
                        <Link href={`/organizations/${organization.id}/projects`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
