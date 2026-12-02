import {
    taskFilterKeys,
    type Activity,
    type NotificationData,
    type TaskFilters,
    type UserNotification,
} from '../types';

/** Formats an ISO timestamp in the user's timezone, so server and client renders agree. */
export function formatDateTime(iso: string | null | undefined, timeZone = 'UTC'): string {
    if (!iso) return '';
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    try {
        return new Intl.DateTimeFormat('en-CA', {
            timeZone,
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            hour12: false,
        }).format(date);
    } catch {
        return iso.slice(0, 16).replace('T', ' ');
    }
}

export function formatMinutes(minutes: number | null | undefined): string {
    const total = minutes ?? 0;
    return `${Math.floor(total / 60)}h ${total % 60}m`;
}

export function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

export function humanize(value: string): string {
    const words = value.replace(/[_.]/g, ' ');
    return words.charAt(0).toUpperCase() + words.slice(1);
}

/** Paginator labels carry HTML entities such as `&laquo; Previous`. */
export function decodePaginationLabel(label: string): string {
    return label
        .replace(/&laquo;/g, '«')
        .replace(/&raquo;/g, '»')
        .replace(/&amp;/g, '&');
}

export function isOverdue(dueOn: string | null, completedAt: string | null, today: string): boolean {
    return dueOn !== null && completedAt === null && dueOn < today;
}

/** Today's date (YYYY-MM-DD) in the given timezone. */
export function todayIn(timeZone = 'UTC'): string {
    try {
        return new Intl.DateTimeFormat('en-CA', { timeZone }).format(new Date());
    } catch {
        return new Date().toISOString().slice(0, 10);
    }
}

export function describeActivity(activity: Activity, columnName?: (id: unknown) => string): string {
    const props = activity.properties ?? {};
    switch (activity.kind) {
        case 'task_created':
            return 'created the task';
        case 'task_updated': {
            const changes = props.changes;
            const fields = changes && typeof changes === 'object' ? Object.keys(changes) : [];
            return fields.length > 0 ? `updated ${fields.join(', ')}` : 'updated the task';
        }
        case 'task_moved': {
            const name = columnName ?? String;
            return `moved the task from ${name(props.from_column)} to ${name(props.to_column)}`;
        }
        case 'task_assigned':
            return props.to === null || props.to === undefined ? 'unassigned the task' : 'changed the assignee';
        case 'task_completed':
            return 'completed the task';
        case 'task_reopened':
            return 'reopened the task';
        case 'comment_posted':
            return 'commented';
        case 'attachment_uploaded':
            return typeof props.filename === 'string' ? `attached ${props.filename}` : 'added an attachment';
        case 'member_joined':
            return 'joined the organization';
        default:
            return humanize(activity.kind);
    }
}

export function describeNotification(notification: UserNotification): string {
    const data: NotificationData = notification.data ?? {};
    const actor = data.actor_name ?? 'Someone';
    const task = data.task_key ? `${data.task_key} ${data.task_title ?? ''}`.trim() : 'a task';
    switch (notification.kind) {
        case 'task_assigned':
            return `${actor} assigned you to ${task}`;
        case 'mentioned':
            return `${actor} mentioned you on ${task}`;
        case 'commented':
            return `${actor} commented on ${task}`;
        case 'due_soon':
            return `${task} is due tomorrow`;
        default:
            return `${humanize(notification.kind)}: ${task}`;
    }
}

/** Drops empty filter values so URLs and saved filters only carry what the user chose. */
export function compactFilters(filters: TaskFilters): Record<string, string> {
    const result: Record<string, string> = {};
    for (const key of taskFilterKeys) {
        const value = filters[key];
        if (value !== null && value !== undefined && value !== '') result[key] = String(value);
    }
    return result;
}

export function filtersQuery(filters: TaskFilters): string {
    const query = new URLSearchParams(compactFilters(filters)).toString();
    return query ? `?${query}` : '';
}
