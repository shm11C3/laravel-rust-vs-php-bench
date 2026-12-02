import { Link } from '@inertiajs/react';

import { RoleBadge } from '../components/badges';
import TaskList from '../components/TaskList';
import { Card, EmptyState, PageHeader } from '../components/ui';
import AppLayout from '../layouts/AppLayout';
import { describeNotification, formatDateTime } from '../lib/format';
import { useTimezone } from '../lib/shared';
import type { Role, TaskSummary, UserNotification } from '../types';

type DashboardTask = TaskSummary & { project: { id: number; key: string; name: string } };

interface Props {
    assigned: DashboardTask[];
    overdue: DashboardTask[];
    due_this_week: DashboardTask[];
    notifications: UserNotification[];
    organizations: { id: number; name: string; role: Role }[];
}

export default function Dashboard({ assigned, overdue, due_this_week, notifications, organizations }: Props) {
    const timezone = useTimezone();

    return (
        <AppLayout title="Dashboard">
            <PageHeader title="Dashboard" />
            <div className="grid gap-6 lg:grid-cols-3">
                <div className="flex flex-col gap-6 lg:col-span-2">
                    <Card title={`Overdue (${overdue.length})`}>
                        <TaskList tasks={overdue} showProject empty="Nothing overdue." />
                    </Card>
                    <Card title={`Due this week (${due_this_week.length})`}>
                        <TaskList tasks={due_this_week} showProject empty="Nothing due this week." />
                    </Card>
                    <Card title="Assigned to me">
                        <TaskList tasks={assigned} showProject empty="No open tasks are assigned to you." />
                    </Card>
                </div>
                <div className="flex flex-col gap-6">
                    <Card
                        title="Organizations"
                        actions={
                            <Link href="/organizations/create" className="text-xs text-zinc-600 hover:underline">
                                New
                            </Link>
                        }
                    >
                        {organizations.length === 0 ? (
                            <EmptyState>You don't belong to any organization yet.</EmptyState>
                        ) : (
                            <ul className="divide-y divide-zinc-100">
                                {organizations.map((organization) => (
                                    <li key={organization.id} className="flex items-center justify-between py-2">
                                        <Link
                                            href={`/organizations/${organization.id}`}
                                            className="text-sm font-medium hover:underline"
                                        >
                                            {organization.name}
                                        </Link>
                                        <RoleBadge role={organization.role} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                    <Card
                        title="Recent notifications"
                        actions={
                            <Link href="/notifications" className="text-xs text-zinc-600 hover:underline">
                                All
                            </Link>
                        }
                    >
                        {notifications.length === 0 ? (
                            <EmptyState>No notifications.</EmptyState>
                        ) : (
                            <ul className="divide-y divide-zinc-100">
                                {notifications.map((notification) => (
                                    <li key={notification.id} className="py-2 text-sm">
                                        <p className={notification.read_at ? 'text-zinc-500' : 'font-medium'}>
                                            {notification.task ? (
                                                <Link
                                                    href={`/tasks/${notification.task.id}`}
                                                    className="hover:underline"
                                                >
                                                    {describeNotification(notification)}
                                                </Link>
                                            ) : (
                                                describeNotification(notification)
                                            )}
                                        </p>
                                        <p className="text-xs text-zinc-400">
                                            {formatDateTime(notification.created_at, timezone)}
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                </div>
            </div>
        </AppLayout>
    );
}
