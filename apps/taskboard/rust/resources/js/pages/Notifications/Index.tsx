import { Link, router } from '@inertiajs/react';

import { Button } from '../../components/form';
import { Card, EmptyState, PageHeader, Pagination } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { describeNotification, formatDateTime } from '../../lib/format';
import { useShared, useTimezone } from '../../lib/shared';
import type { Paginated, UserNotification } from '../../types';

interface Props {
    notifications: Paginated<UserNotification>;
}

const options = { preserveScroll: true };

export default function NotificationsIndex({ notifications }: Props) {
    const { unread_notifications } = useShared();
    const timezone = useTimezone();

    const markRead = (id: number | null) => router.post('/notification-reads', { notification_id: id }, options);
    const markUnread = (id: number) => router.delete(`/notification-reads/${id}`, options);

    return (
        <AppLayout title="Notifications">
            <PageHeader
                title="Notifications"
                subtitle={`${unread_notifications} unread`}
                actions={
                    <Button variant="secondary" disabled={unread_notifications === 0} onClick={() => markRead(null)}>
                        Mark all as read
                    </Button>
                }
            />
            <Card>
                {notifications.data.length === 0 ? (
                    <EmptyState>You have no notifications.</EmptyState>
                ) : (
                    <ul className="divide-y divide-zinc-100">
                        {notifications.data.map((notification) => {
                            const unread = notification.read_at === null;
                            return (
                                <li key={notification.id} className="flex flex-wrap items-start gap-3 py-3 text-sm">
                                    <span
                                        aria-hidden
                                        className={`mt-1.5 size-2 shrink-0 rounded-full ${unread ? 'bg-sky-500' : 'bg-transparent'}`}
                                    />
                                    <div className="min-w-0 flex-1">
                                        <p className={unread ? 'font-medium' : 'text-zinc-600'}>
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
                                        {notification.data?.excerpt && (
                                            <p className="mt-0.5 line-clamp-2 text-zinc-500">
                                                {notification.data.excerpt}
                                            </p>
                                        )}
                                        <p className="mt-0.5 text-xs text-zinc-400">
                                            {formatDateTime(notification.created_at, timezone)}
                                        </p>
                                    </div>
                                    {unread ? (
                                        <Button variant="ghost" size="sm" onClick={() => markRead(notification.id)}>
                                            Mark read
                                        </Button>
                                    ) : (
                                        <Button variant="ghost" size="sm" onClick={() => markUnread(notification.id)}>
                                            Mark unread
                                        </Button>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                )}
                <Pagination links={notifications.links} />
            </Card>
        </AppLayout>
    );
}
