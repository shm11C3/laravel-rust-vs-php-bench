import { Link } from '@inertiajs/react';

import { Badge } from '../../components/badges';
import { OrganizationNav, ReportNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import type { OrganizationRef, WorkloadRow } from '../../types';

interface Props {
    organization: OrganizationRef;
    rows: WorkloadRow[];
    unassigned: { open_tasks: number; overdue_tasks: number };
}

export default function ReportsWorkload({ organization, rows, unassigned }: Props) {
    const busiest = Math.max(0, ...rows.map((row) => row.open_tasks));

    return (
        <AppLayout title={`Workload - ${organization.name}`}>
            <OrganizationNav organization={organization} current="reports" />
            <ReportNav organizationId={organization.id} current="workload" />
            <PageHeader
                title="Workload"
                subtitle="Open tasks assigned to each member, excluding archived projects. Overdue uses each assignee's timezone."
            />
            <Card>
                {rows.length === 0 ? (
                    <EmptyState>No members to report on.</EmptyState>
                ) : (
                    <Table head={['Member', 'Open', 'Overdue', 'Estimate', 'By project']}>
                        {rows.map((row) => (
                            <tr key={row.user.id}>
                                <Td className="font-medium whitespace-nowrap">{row.user.name}</Td>
                                <Td className="min-w-32">
                                    <div className="flex items-center gap-2">
                                        <span className="w-8 tabular-nums">{row.open_tasks}</span>
                                        <div className="h-1.5 flex-1 rounded-full bg-zinc-100">
                                            <div
                                                className="h-1.5 rounded-full bg-zinc-700"
                                                style={{
                                                    width: `${busiest > 0 ? (row.open_tasks / busiest) * 100 : 0}%`,
                                                }}
                                            />
                                        </div>
                                    </div>
                                </Td>
                                <Td className="tabular-nums">
                                    {row.overdue_tasks > 0 ? <Badge tone="red">{row.overdue_tasks}</Badge> : 0}
                                </Td>
                                <Td className="font-mono text-xs whitespace-nowrap">{row.estimate_formatted}</Td>
                                <Td>
                                    {row.projects.length === 0 ? (
                                        <span className="text-zinc-400">—</span>
                                    ) : (
                                        <ul className="flex flex-wrap gap-1.5">
                                            {row.projects.map((project) => (
                                                <li key={project.id}>
                                                    <Link
                                                        href={`/projects/${project.id}/tasks?assignee=${row.user.id}`}
                                                        title={project.name}
                                                        className="inline-flex items-center gap-1 rounded-full border border-zinc-200 px-2 py-0.5 text-xs hover:bg-zinc-100"
                                                    >
                                                        <span className="font-mono text-zinc-500">{project.key}</span>
                                                        <span className="font-medium">{project.open_tasks}</span>
                                                    </Link>
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                </Td>
                            </tr>
                        ))}
                        <tr className="bg-zinc-50">
                            <Td className="text-zinc-500 italic">Unassigned</Td>
                            <Td className="tabular-nums">{unassigned.open_tasks}</Td>
                            <Td className="tabular-nums">
                                {unassigned.overdue_tasks > 0 ? (
                                    <Badge tone="red">{unassigned.overdue_tasks}</Badge>
                                ) : (
                                    0
                                )}
                            </Td>
                            <Td colSpan={2} />
                        </tr>
                    </Table>
                )}
            </Card>
        </AppLayout>
    );
}
