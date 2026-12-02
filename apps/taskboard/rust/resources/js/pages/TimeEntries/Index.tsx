import { Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, numberOrNull, TextInput } from '../../components/form';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatMinutes, todayIn } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { TaskSummary, UserRef } from '../../types';

interface TimeEntry {
    id: number;
    spent_on: string;
    minutes: number;
    note: string | null;
    user: UserRef;
    can_delete: boolean;
}

interface Props {
    task: TaskSummary;
    entries: TimeEntry[];
    total_minutes: number;
}

export default function TimeEntriesIndex({ task, entries, total_minutes }: Props) {
    const timezone = useTimezone();
    const form = useForm(() => ({
        spent_on: todayIn(timezone),
        minutes: null as number | null,
        note: null as string | null,
    }));

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/tasks/${task.id}/time-entries`, {
            preserveScroll: true,
            onSuccess: () => form.reset('minutes', 'note'),
        });
    };

    const destroy = (entry: TimeEntry) => {
        if (confirm(`Delete ${formatMinutes(entry.minutes)} logged on ${entry.spent_on}?`)) {
            router.delete(`/time-entries/${entry.id}`, { preserveScroll: true });
        }
    };

    return (
        <AppLayout title={`Time - ${task.key}`}>
            <div className="mb-2 text-sm text-zinc-500">
                <Link href={`/tasks/${task.id}`} className="hover:text-zinc-800">
                    ← {task.key} {task.title}
                </Link>
            </div>
            <PageHeader title="Time entries" subtitle={`Total: ${formatMinutes(total_minutes)}`} />
            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    {entries.length === 0 ? (
                        <EmptyState>No time logged yet.</EmptyState>
                    ) : (
                        <Table head={['Date', 'Person', 'Time', 'Note', '']}>
                            {entries.map((entry) => (
                                <tr key={entry.id}>
                                    <Td className="whitespace-nowrap">{entry.spent_on}</Td>
                                    <Td>{entry.user.name}</Td>
                                    <Td className="whitespace-nowrap">{formatMinutes(entry.minutes)}</Td>
                                    <Td className="text-zinc-600">{entry.note}</Td>
                                    <Td className="text-right">
                                        {entry.can_delete && (
                                            <Button variant="danger" size="sm" onClick={() => destroy(entry)}>
                                                Delete
                                            </Button>
                                        )}
                                    </Td>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
                <Card title="Log time">
                    <form onSubmit={submit} className="flex flex-col gap-3">
                        <Field label="Date" htmlFor="spent_on" error={form.errors.spent_on}>
                            <TextInput
                                id="spent_on"
                                type="date"
                                required
                                value={form.data.spent_on}
                                onChange={(event) => form.setData('spent_on', event.target.value)}
                            />
                        </Field>
                        <Field label="Minutes" htmlFor="minutes" error={form.errors.minutes}>
                            <TextInput
                                id="minutes"
                                type="number"
                                min={1}
                                max={1440}
                                required
                                value={form.data.minutes ?? ''}
                                onChange={(event) => form.setData('minutes', numberOrNull(event.target.value))}
                            />
                        </Field>
                        <Field label="Note" htmlFor="note" error={form.errors.note}>
                            <TextInput
                                id="note"
                                maxLength={500}
                                value={form.data.note ?? ''}
                                onChange={(event) => form.setData('note', event.target.value || null)}
                            />
                        </Field>
                        <Button type="submit" disabled={form.processing}>
                            Log time
                        </Button>
                    </form>
                </Card>
            </div>
        </AppLayout>
    );
}
