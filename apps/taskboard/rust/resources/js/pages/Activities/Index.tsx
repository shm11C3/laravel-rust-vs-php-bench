import { Link } from '@inertiajs/react';

import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Pagination } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { describeActivity, formatDateTime } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { Activity, Paginated, Project } from '../../types';

interface Props {
    project: Project;
    activities: Paginated<Activity>;
}

export default function ActivitiesIndex({ project, activities }: Props) {
    const timezone = useTimezone();

    return (
        <AppLayout title={`Activity - ${project.name}`}>
            <ProjectNav project={project} current="activities" />
            <PageHeader title="Activity" />
            <Card>
                {activities.data.length === 0 ? (
                    <EmptyState>No activity yet.</EmptyState>
                ) : (
                    <ol className="divide-y divide-zinc-100">
                        {activities.data.map((activity) => (
                            <li
                                key={activity.id}
                                className="flex flex-wrap items-baseline gap-x-2 gap-y-1 py-2 text-sm"
                            >
                                <span className="font-medium">{activity.user?.name ?? 'System'}</span>
                                <span className="text-zinc-600">{describeActivity(activity)}</span>
                                {activity.task && (
                                    <Link href={`/tasks/${activity.task.id}`} className="hover:underline">
                                        <span className="font-mono text-xs text-zinc-500">{activity.task.key}</span>{' '}
                                        {activity.task.title}
                                    </Link>
                                )}
                                <span className="ml-auto text-xs text-zinc-400">
                                    {formatDateTime(activity.created_at, timezone)}
                                </span>
                            </li>
                        ))}
                    </ol>
                )}
                <Pagination links={activities.links} />
            </Card>
        </AppLayout>
    );
}
