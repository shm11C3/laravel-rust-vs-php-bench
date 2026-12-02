import { router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, numberOrNull, Select } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { Project, UserRef, UserWithEmail } from '../../types';

interface ProjectMember {
    id: number;
    user: UserWithEmail;
}

interface Props {
    project: Project;
    members: ProjectMember[];
    candidates: UserRef[];
}

export default function ProjectMembersIndex({ project, members, candidates }: Props) {
    const form = useForm({ user_id: null as number | null });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/projects/${project.id}/members`, { preserveScroll: true, onSuccess: () => form.reset() });
    };

    const remove = (member: ProjectMember) => {
        if (confirm(`Remove ${member.user.name} from ${project.name}?`)) {
            router.delete(`/project-members/${member.id}`, { preserveScroll: true });
        }
    };

    return (
        <AppLayout title={`Members - ${project.name}`}>
            <ProjectNav project={project} current="members" />
            <PageHeader
                title="Project members"
                subtitle={
                    project.visibility === 'private'
                        ? 'Only these members and organization admins can see this private project.'
                        : 'This project is visible to the whole organization.'
                }
            />
            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    {members.length === 0 ? (
                        <EmptyState>No project members.</EmptyState>
                    ) : (
                        <Table head={['Name', 'Email', '']}>
                            {members.map((member) => (
                                <tr key={member.id}>
                                    <Td className="font-medium">{member.user.name}</Td>
                                    <Td className="text-zinc-500">{member.user.email}</Td>
                                    <Td className="text-right">
                                        {!project.archived_at && (
                                            <Button variant="danger" size="sm" onClick={() => remove(member)}>
                                                Remove
                                            </Button>
                                        )}
                                    </Td>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
                {!project.archived_at && (
                    <Card title="Add member">
                        <form onSubmit={submit} className="flex flex-col gap-3">
                            <Field label="Organization member" htmlFor="user_id" error={form.errors.user_id}>
                                <Select
                                    id="user_id"
                                    required
                                    value={form.data.user_id ?? ''}
                                    onChange={(event) => form.setData('user_id', numberOrNull(event.target.value))}
                                >
                                    <option value="">Choose a person</option>
                                    {candidates.map((candidate) => (
                                        <option key={candidate.id} value={candidate.id}>
                                            {candidate.name}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Button type="submit" disabled={form.processing || form.data.user_id === null}>
                                Add to project
                            </Button>
                        </form>
                    </Card>
                )}
            </div>
        </AppLayout>
    );
}
