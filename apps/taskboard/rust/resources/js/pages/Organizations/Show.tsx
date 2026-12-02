import { Link, router, usePage } from '@inertiajs/react';

import { Badge, RoleBadge } from '../../components/badges';
import { Button, buttonClass } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, ErrorBanner, PageHeader, ProgressBar, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import { firstError } from '../../lib/shared';
import type { Organization, PlanUsage, Project, Role } from '../../types';

interface Props {
    organization: Organization;
    role: Role;
    projects: (Project & { open_tasks_count: number })[];
    members_count: number;
    usage?: PlanUsage;
}

export default function OrganizationsShow({ organization, role, projects, members_count, usage }: Props) {
    const canManage = role === 'owner' || role === 'admin';
    const { errors } = usePage().props;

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
            <ErrorBanner message={firstError(errors.plan)} />
            {usage && (
                <Card title={`${humanize(organization.plan)} plan usage`} className="mb-6">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <UsageMeter
                            label="Projects"
                            hint="Archived projects do not count."
                            used={usage.projects}
                            limit={usage.projects_limit}
                        />
                        <UsageMeter
                            label="Members"
                            hint="Members plus pending invitations."
                            used={usage.members}
                            limit={usage.members_limit}
                        />
                    </div>
                </Card>
            )}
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

interface UsageMeterProps {
    label: string;
    hint: string;
    used: number;
    limit: number | null;
}

function UsageMeter({ label, hint, used, limit }: UsageMeterProps) {
    const full = limit !== null && used >= limit;
    return (
        <div>
            <div className="mb-1 flex items-baseline justify-between gap-2 text-sm">
                <span className="font-medium text-zinc-800">{label}</span>
                <span className={full ? 'font-medium text-red-600' : 'text-zinc-600'}>
                    {limit === null ? `${used} · Unlimited` : `${used} / ${limit}`}
                </span>
            </div>
            {limit !== null && <ProgressBar percent={limit > 0 ? (used / limit) * 100 : 100} label={`${label} used`} />}
            <p className="mt-1 text-xs text-zinc-500">{full ? `Limit reached. ${hint}` : hint}</p>
        </div>
    );
}
