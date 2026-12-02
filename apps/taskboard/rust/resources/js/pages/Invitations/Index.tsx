import { router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { RoleBadge } from '../../components/badges';
import { Button, Field, InputError, Select, TextInput } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime, humanize } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { OrganizationRef, Role, UserRef } from '../../types';

interface Invitation {
    id: number;
    email: string;
    role: Role;
    expires_at: string;
    inviter: UserRef;
}

interface Props {
    organization: OrganizationRef;
    invitations: Invitation[];
}

const invitableRoles: Role[] = ['admin', 'member', 'guest'];

export default function InvitationsIndex({ organization, invitations }: Props) {
    const timezone = useTimezone();
    const form = useForm({ email: '', role: 'member' as Role });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/organizations/${organization.id}/invitations`, {
            preserveScroll: true,
            onSuccess: () => form.reset('email'),
        });
    };

    const revoke = (invitation: Invitation) => {
        if (confirm(`Revoke the invitation for ${invitation.email}?`)) {
            router.delete(`/invitations/${invitation.id}`, { preserveScroll: true });
        }
    };

    return (
        <AppLayout title={`Invitations - ${organization.name}`}>
            <OrganizationNav organization={organization} current="invitations" />
            <PageHeader title="Invitations" />
            <div className="grid gap-6 lg:grid-cols-3">
                <Card title="Pending invitations" className="lg:col-span-2">
                    {invitations.length === 0 ? (
                        <EmptyState>No pending invitations.</EmptyState>
                    ) : (
                        <Table head={['Email', 'Role', 'Invited by', 'Expires', '']}>
                            {invitations.map((invitation) => (
                                <tr key={invitation.id}>
                                    <Td className="font-medium">{invitation.email}</Td>
                                    <Td>
                                        <RoleBadge role={invitation.role} />
                                    </Td>
                                    <Td className="text-zinc-500">{invitation.inviter.name}</Td>
                                    <Td className="text-zinc-500">{formatDateTime(invitation.expires_at, timezone)}</Td>
                                    <Td className="text-right">
                                        <Button variant="danger" size="sm" onClick={() => revoke(invitation)}>
                                            Revoke
                                        </Button>
                                    </Td>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
                <Card title="Invite someone">
                    <form onSubmit={submit} className="flex flex-col gap-4">
                        <Field label="Email" htmlFor="email" error={form.errors.email}>
                            <TextInput
                                id="email"
                                type="email"
                                required
                                maxLength={255}
                                value={form.data.email}
                                onChange={(event) => form.setData('email', event.target.value)}
                            />
                        </Field>
                        <Field label="Role" htmlFor="role" error={form.errors.role}>
                            <Select
                                id="role"
                                value={form.data.role}
                                onChange={(event) => form.setData('role', event.target.value as Role)}
                            >
                                {invitableRoles.map((role) => (
                                    <option key={role} value={role}>
                                        {humanize(role)}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <InputError message={(form.errors as Record<string, string | undefined>).plan} />
                        <Button type="submit" disabled={form.processing}>
                            Send invitation
                        </Button>
                    </form>
                </Card>
            </div>
        </AppLayout>
    );
}
