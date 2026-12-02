import { Link } from '@inertiajs/react';

import type { OrganizationRef } from '../types';
import { Badge } from './badges';
import { SubNav } from './ui';

type ProjectTab =
    | 'board'
    | 'tasks'
    | 'milestones'
    | 'templates'
    | 'labels'
    | 'custom-fields'
    | 'members'
    | 'activities'
    | 'saved-filters'
    | 'time-report';

interface ProjectNavProps {
    project: { id: number; key: string; name: string; organization_id: number; archived_at?: string | null };
    current: ProjectTab;
}

export function ProjectNav({ project, current }: ProjectNavProps) {
    const base = `/projects/${project.id}`;
    const tabs: [ProjectTab, string, string][] = [
        ['board', 'Board', base],
        ['tasks', 'Tasks', `${base}/tasks`],
        ['milestones', 'Milestones', `${base}/milestones`],
        ['templates', 'Templates', `${base}/templates`],
        ['labels', 'Labels', `${base}/labels`],
        ['custom-fields', 'Custom fields', `${base}/custom-fields`],
        ['members', 'Members', `${base}/members`],
        ['activities', 'Activity', `${base}/activities`],
        ['saved-filters', 'Saved filters', `${base}/saved-filters`],
        ['time-report', 'Time report', `${base}/time-report`],
    ];

    return (
        <>
            <div className="mb-2 flex items-center gap-2 text-sm text-zinc-500">
                <Link href={`/organizations/${project.organization_id}`} className="hover:text-zinc-800">
                    Organization
                </Link>
                <span>/</span>
                <Link href={base} className="font-medium text-zinc-700 hover:text-zinc-900">
                    {project.key} · {project.name}
                </Link>
                {project.archived_at && <Badge tone="amber">Archived</Badge>}
            </div>
            <SubNav items={tabs.map(([tab, label, href]) => ({ href, label, active: tab === current }))} />
        </>
    );
}

type OrganizationTab =
    | 'overview'
    | 'projects'
    | 'members'
    | 'invitations'
    | 'automation'
    | 'webhooks'
    | 'audit-logs'
    | 'reports'
    | 'search';

interface OrganizationNavProps {
    organization: OrganizationRef;
    current: OrganizationTab;
    canManage?: boolean;
}

export function OrganizationNav({ organization, current, canManage = true }: OrganizationNavProps) {
    const base = `/organizations/${organization.id}`;
    const tabs: [OrganizationTab, string, string, boolean][] = [
        ['overview', 'Overview', base, true],
        ['projects', 'Projects', `${base}/projects`, true],
        ['members', 'Members', `${base}/memberships`, true],
        ['invitations', 'Invitations', `${base}/invitations`, canManage],
        ['automation', 'Automation', `${base}/automation-rules`, canManage],
        ['webhooks', 'Webhooks', `${base}/webhooks`, canManage],
        ['audit-logs', 'Audit log', `${base}/audit-logs`, canManage],
        ['reports', 'Reports', `${base}/reports/workload`, canManage],
        ['search', 'Search', `${base}/search`, true],
    ];

    return (
        <>
            <div className="mb-2 text-sm text-zinc-500">
                <Link href="/organizations" className="hover:text-zinc-800">
                    Organizations
                </Link>
                <span className="mx-2">/</span>
                <Link href={base} className="font-medium text-zinc-700 hover:text-zinc-900">
                    {organization.name}
                </Link>
            </div>
            <SubNav
                items={tabs
                    .filter(([, , , visible]) => visible)
                    .map(([tab, label, href]) => ({ href, label, active: tab === current }))}
            />
        </>
    );
}

type ReportTab = 'workload' | 'cycle-time';

/** Switches between the organization reports, which share the Reports tab. */
export function ReportNav({ organizationId, current }: { organizationId: number; current: ReportTab }) {
    const base = `/organizations/${organizationId}/reports`;
    const reports: [ReportTab, string][] = [
        ['workload', 'Workload'],
        ['cycle-time', 'Cycle time'],
    ];

    return (
        <div className="mb-4 inline-flex rounded-md border border-zinc-200 bg-white p-0.5 text-sm">
            {reports.map(([report, label]) => (
                <Link
                    key={report}
                    href={`${base}/${report}`}
                    className={`rounded px-3 py-1 ${
                        report === current ? 'bg-zinc-900 text-white' : 'text-zinc-600 hover:text-zinc-900'
                    }`}
                >
                    {label}
                </Link>
            ))}
        </div>
    );
}
