import { Link } from '@inertiajs/react';

import { Badge, RoleBadge } from '../../components/badges';
import { buttonClass } from '../../components/form';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import type { Organization, Role } from '../../types';

interface Props {
    organizations: (Organization & { role: Role })[];
}

export default function OrganizationsIndex({ organizations }: Props) {
    return (
        <AppLayout title="Organizations">
            <PageHeader
                title="Organizations"
                actions={
                    <Link href="/organizations/create" className={buttonClass()}>
                        New organization
                    </Link>
                }
            />
            <Card>
                {organizations.length === 0 ? (
                    <EmptyState>You don't belong to any organization yet.</EmptyState>
                ) : (
                    <Table head={['Name', 'Slug', 'Plan', 'Your role']}>
                        {organizations.map((organization) => (
                            <tr key={organization.id}>
                                <Td>
                                    <Link
                                        href={`/organizations/${organization.id}`}
                                        className="font-medium hover:underline"
                                    >
                                        {organization.name}
                                    </Link>
                                </Td>
                                <Td className="text-zinc-500">{organization.slug}</Td>
                                <Td>
                                    <Badge>{humanize(organization.plan)}</Badge>
                                </Td>
                                <Td>
                                    <RoleBadge role={organization.role} />
                                </Td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Card>
        </AppLayout>
    );
}
