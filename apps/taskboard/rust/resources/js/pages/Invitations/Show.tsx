import { useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { RoleBadge } from '../../components/badges';
import { Button, InputError } from '../../components/form';
import { Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { OrganizationRef, Role } from '../../types';

interface Props {
    invitation: {
        email: string;
        role: Role;
        expires_at: string;
        organization: OrganizationRef;
    };
}

/** The token isn't a prop (it is never serialized), so it is read from the `/invitations/{token}` URL. */
function tokenFromUrl(url: string): string {
    const path = url.split(/[?#]/)[0];
    return decodeURIComponent(path.slice(path.lastIndexOf('/') + 1));
}

export default function InvitationsShow({ invitation }: Props) {
    const timezone = useTimezone();
    const form = useForm({ token: tokenFromUrl(usePage().url) });

    const accept = (event: FormEvent) => {
        event.preventDefault();
        form.post('/invitation-acceptances');
    };

    return (
        <AppLayout title="Invitation">
            <PageHeader title={`Join ${invitation.organization.name}`} />
            <Card className="max-w-xl">
                <dl className="mb-4 grid grid-cols-3 gap-2 text-sm">
                    <dt className="text-zinc-500">Organization</dt>
                    <dd className="col-span-2 font-medium">{invitation.organization.name}</dd>
                    <dt className="text-zinc-500">Invited email</dt>
                    <dd className="col-span-2">{invitation.email}</dd>
                    <dt className="text-zinc-500">Role</dt>
                    <dd className="col-span-2">
                        <RoleBadge role={invitation.role} />
                    </dd>
                    <dt className="text-zinc-500">Expires</dt>
                    <dd className="col-span-2">{formatDateTime(invitation.expires_at, timezone)}</dd>
                </dl>
                <form onSubmit={accept}>
                    <InputError message={form.errors.token} />
                    <Button type="submit" className="mt-2" disabled={form.processing}>
                        Accept invitation
                    </Button>
                </form>
            </Card>
        </AppLayout>
    );
}
