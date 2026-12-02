import { router, usePage } from '@inertiajs/react';

import { RoleBadge } from '../../components/badges';
import { Button, InputError, Select } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime, humanize } from '../../lib/format';
import { useShared, useTimezone } from '../../lib/shared';
import { roles, type OrganizationRef, type Role, type UserWithEmail } from '../../types';

interface Membership {
    id: number;
    role: Role;
    user: UserWithEmail;
    created_at: string;
}

interface Props {
    organization: OrganizationRef;
    memberships: Membership[];
    can_manage: boolean;
}

export default function MembershipsIndex({ organization, memberships, can_manage }: Props) {
    const { auth } = useShared();
    const { errors } = usePage().props;
    const timezone = useTimezone();

    const changeRole = (membership: Membership, role: Role) => {
        router.put(`/memberships/${membership.id}`, { role }, { preserveScroll: true });
    };

    const remove = (membership: Membership) => {
        const self = membership.user.id === auth.user?.id;
        const message = self
            ? `Leave ${organization.name}?`
            : `Remove ${membership.user.name} from ${organization.name}?`;
        if (confirm(message)) router.delete(`/memberships/${membership.id}`, { preserveScroll: true });
    };

    return (
        <AppLayout title={`Members - ${organization.name}`}>
            <OrganizationNav organization={organization} current="members" canManage={can_manage} />
            <PageHeader title="Members" subtitle={`${memberships.length} members`} />
            <Card>
                <InputError message={errors.role} />
                <InputError message={errors.membership} />
                <Table head={['Name', 'Email', 'Role', 'Joined', '']}>
                    {memberships.map((membership) => {
                        const self = membership.user.id === auth.user?.id;
                        return (
                            <tr key={membership.id}>
                                <Td className="font-medium">
                                    {membership.user.name}
                                    {self && <span className="ml-1 text-xs text-zinc-400">(you)</span>}
                                </Td>
                                <Td className="text-zinc-500">{membership.user.email}</Td>
                                <Td>
                                    {can_manage ? (
                                        <Select
                                            aria-label={`Role of ${membership.user.name}`}
                                            value={membership.role}
                                            className="w-32"
                                            onChange={(event) => changeRole(membership, event.target.value as Role)}
                                        >
                                            {roles.map((role) => (
                                                <option key={role} value={role}>
                                                    {humanize(role)}
                                                </option>
                                            ))}
                                        </Select>
                                    ) : (
                                        <RoleBadge role={membership.role} />
                                    )}
                                </Td>
                                <Td className="text-zinc-500">{formatDateTime(membership.created_at, timezone)}</Td>
                                <Td className="text-right">
                                    {(can_manage || self) && (
                                        <Button variant="danger" size="sm" onClick={() => remove(membership)}>
                                            {self ? 'Leave' : 'Remove'}
                                        </Button>
                                    )}
                                </Td>
                            </tr>
                        );
                    })}
                </Table>
            </Card>
        </AppLayout>
    );
}
