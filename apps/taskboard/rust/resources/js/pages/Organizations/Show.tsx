import { Link, router } from '@inertiajs/react';

import { Badge, RoleBadge } from '../../components/badges';
import { Button, buttonClass } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import type { Organization, Project, Role } from '../../types';

interface Props {
    organization: Organization;
    role: Role;
    projects: (Project & { open_tasks_count: number })[];
    members_count: number;
}

export default function OrganizationsShow({ organization, role, projects, members_count }: Props) {
    const canManage = role === 'owner' || role === 'admin';

    const destroy = () => {
        if (confirm(`Delete ${organization.name} and everything in it? This cannot be undone.`)) {
            router.delete(`/organizations/${organization.id}`);
        }
    };

    return (
        <AppLayout title={organization.name}>
            <OrganizationNav organization={organization} current="overview" canManage={canManage} />
            <PageHeader
                title={organization.name}
                subtitle={
                    <span className="inline-flex items-center gap-2">
                        <Badge>{humanize(organization.plan)}</Badge>
                        <RoleBadge role={role} />
                        <span>
                            {members_count} {members_count === 1 ? 'member' : 'members'}
                        </span>
                    </span>
                }
                actions={
                    <>
                        {role !== 'guest' && (
                            <Link href={`/organizations/${organization.id}/projects/create`} className={buttonClass()}>
                                New project
                            </Link>
                        )}
                        {canManage && (
                            <Link href={`/organizations/${organization.id}/edit`} className={buttonClass('secondary')}>
                                Edit
                            </Link>
                        )}
                        {role === 'owner' && (
                            <Button variant="danger" onClick={destroy}>
                                Delete
                            </Button>
                        )}
                    </>
                }
            />
            <Card title="Projects">
                {projects.length === 0 ? (
                    <EmptyState>No projects yet.</EmptyState>
                ) : (
                    <Table head={['Key', 'Name', 'Visibility', 'Open tasks', '']}>
                        {projects.map((project) => (
                            <tr key={project.id}>
                                <Td className="font-mono text-xs text-zinc-500">{project.key}</Td>
                                <Td>
                                    <Link href={`/projects/${project.id}`} className="font-medium hover:underline">
                                        {project.name}
                                    </Link>
                                </Td>
                                <Td>
                                    <Badge tone={project.visibility === 'private' ? 'amber' : 'gray'}>
                                        {humanize(project.visibility)}
                                    </Badge>
                                </Td>
                                <Td>{project.open_tasks_count}</Td>
                                <Td>{project.archived_at && <Badge tone="amber">Archived</Badge>}</Td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Card>
        </AppLayout>
    );
}
