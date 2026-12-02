import { Link } from '@inertiajs/react';

import { Badge } from '../../components/badges';
import { buttonClass } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import type { OrganizationRef, Project, UserRef } from '../../types';

interface Props {
    organization: OrganizationRef;
    projects: (Project & { open_tasks_count: number; lead: UserRef | null })[];
    archived: boolean;
}

export default function ProjectsIndex({ organization, projects, archived }: Props) {
    const base = `/organizations/${organization.id}/projects`;

    return (
        <AppLayout title={`Projects - ${organization.name}`}>
            <OrganizationNav organization={organization} current="projects" />
            <PageHeader
                title={archived ? 'Archived projects' : 'Projects'}
                actions={
                    <>
                        <Link href={archived ? base : `${base}?archived=1`} className={buttonClass('secondary')}>
                            {archived ? 'Show active' : 'Show archived'}
                        </Link>
                        <Link href={`${base}/create`} className={buttonClass()}>
                            New project
                        </Link>
                    </>
                }
            />
            <Card>
                {projects.length === 0 ? (
                    <EmptyState>{archived ? 'No archived projects.' : 'No projects yet.'}</EmptyState>
                ) : (
                    <Table head={['Key', 'Name', 'Lead', 'Visibility', 'Open tasks']}>
                        {projects.map((project) => (
                            <tr key={project.id}>
                                <Td className="font-mono text-xs text-zinc-500">{project.key}</Td>
                                <Td>
                                    <Link href={`/projects/${project.id}`} className="font-medium hover:underline">
                                        {project.name}
                                    </Link>
                                    {project.description && (
                                        <p className="line-clamp-1 text-xs text-zinc-500">{project.description}</p>
                                    )}
                                </Td>
                                <Td className="text-zinc-600">{project.lead?.name ?? '—'}</Td>
                                <Td>
                                    <Badge tone={project.visibility === 'private' ? 'amber' : 'gray'}>
                                        {humanize(project.visibility)}
                                    </Badge>
                                </Td>
                                <Td>{project.open_tasks_count}</Td>
                            </tr>
                        ))}
                    </Table>
                )}
            </Card>
        </AppLayout>
    );
}
