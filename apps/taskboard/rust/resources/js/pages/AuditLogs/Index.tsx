import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Badge } from '../../components/badges';
import { Button, Field, Select } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Pagination, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime, humanize } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import type { AuditLog, OrganizationRef, Paginated, UserRef } from '../../types';

interface Props {
    organization: OrganizationRef;
    logs: Paginated<AuditLog>;
    filters: { action?: string | null; user?: string | number | null };
    actions: string[];
}

type Draft = { action: string; user: string };

const text = (value: string | number | null | undefined) =>
    value === null || value === undefined ? '' : String(value);

export default function AuditLogsIndex({ organization, logs, filters, actions }: Props) {
    const timezone = useTimezone();
    const base = `/organizations/${organization.id}/audit-logs`;
    const [draft, setDraft] = useState<Draft>({ action: text(filters.action), user: text(filters.user) });
    const users = knownUsers(logs.data, draft.user);

    const apply = (next: Draft) => {
        const query: Record<string, string> = {};
        if (next.action !== '') query.action = next.action;
        if (next.user !== '') query.user = next.user;
        router.get(base, query, { preserveState: true, preserveScroll: true });
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();
        apply(draft);
    };

    const filterByUser = (user: UserRef) => {
        const next = { ...draft, user: String(user.id) };
        setDraft(next);
        apply(next);
    };

    const clear = () => {
        setDraft({ action: '', user: '' });
        router.get(base);
    };

    return (
        <AppLayout title={`Audit log - ${organization.name}`}>
            <OrganizationNav organization={organization} current="audit-logs" />
            <PageHeader
                title="Audit log"
                subtitle={`${logs.total} administrative ${logs.total === 1 ? 'change' : 'changes'}, newest first`}
            />

            <Card className="mb-6">
                <form onSubmit={submit} className="flex flex-wrap items-end gap-3">
                    <Field label="Action" htmlFor="filter-action">
                        <Select
                            id="filter-action"
                            value={draft.action}
                            onChange={(event) => setDraft({ ...draft, action: event.target.value })}
                        >
                            <option value="">Any action</option>
                            {actions.map((action) => (
                                <option key={action} value={action}>
                                    {action}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label="User" htmlFor="filter-user">
                        <Select
                            id="filter-user"
                            value={draft.user}
                            onChange={(event) => setDraft({ ...draft, user: event.target.value })}
                        >
                            <option value="">Anyone</option>
                            {users.map((user) => (
                                <option key={user.id} value={user.id}>
                                    {user.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <div className="flex gap-2">
                        <Button type="submit">Filter</Button>
                        <Button variant="ghost" onClick={clear}>
                            Clear
                        </Button>
                    </div>
                </form>
                <p className="mt-2 text-xs text-zinc-500">Click a name in the log to see only that person's changes.</p>
            </Card>

            <Card>
                {logs.data.length === 0 ? (
                    <EmptyState>No audit log entries match these filters.</EmptyState>
                ) : (
                    <Table head={['When', 'Who', 'Action', 'Subject', 'Changes', 'IP']}>
                        {logs.data.map((log) => (
                            <tr key={log.id}>
                                <Td className="text-xs whitespace-nowrap text-zinc-500">
                                    {formatDateTime(log.created_at, timezone)}
                                </Td>
                                <Td className="whitespace-nowrap">
                                    {log.user ? (
                                        <button
                                            type="button"
                                            className="hover:underline"
                                            onClick={() => log.user && filterByUser(log.user)}
                                        >
                                            {log.user.name}
                                        </button>
                                    ) : (
                                        <span className="text-zinc-400">System</span>
                                    )}
                                </Td>
                                <Td>
                                    <Badge tone={actionTone(log.action)}>{log.action}</Badge>
                                </Td>
                                <Td className="text-xs whitespace-nowrap text-zinc-600">
                                    {humanize(log.subject_type)}
                                    {log.subject_id !== null && ` #${log.subject_id}`}
                                </Td>
                                <Td>
                                    <Changes action={log.action} changes={log.changes} />
                                </Td>
                                <Td className="font-mono text-xs text-zinc-500">{log.ip_address ?? '—'}</Td>
                            </tr>
                        ))}
                    </Table>
                )}
                <Pagination links={logs.links} />
            </Card>
        </AppLayout>
    );
}

/** The user filter has no member list of its own, so it offers the people who appear in the log. */
function knownUsers(logs: AuditLog[], selected: string): UserRef[] {
    const users = new Map<number, UserRef>();
    for (const log of logs) if (log.user) users.set(log.user.id, log.user);
    const selectedId = Number(selected);
    if (selected !== '' && !users.has(selectedId)) users.set(selectedId, { id: selectedId, name: `User #${selected}` });
    return [...users.values()].sort((a, b) => a.name.localeCompare(b.name));
}

function actionTone(action: string) {
    if (/\.(deleted|removed|revoked)$/.test(action)) return 'red';
    if (action.endsWith('.created')) return 'green';
    return 'blue';
}

/** Update actions record changed fields as `[before, after]` pairs; other actions record plain values. */
const recordsPairs = (action: string) => /\.(updated|role_changed)$/.test(action);

function Changes({ action, changes }: { action: string; changes: Record<string, unknown> | null }) {
    const entries = Object.entries(changes ?? {});
    if (entries.length === 0) return <span className="text-zinc-400">—</span>;

    return (
        <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 text-xs">
            {entries.map(([key, value]) => (
                <div key={key} className="contents">
                    <dt className="text-zinc-500">{humanize(key)}</dt>
                    <dd className="min-w-0 break-words text-zinc-800">
                        {recordsPairs(action) && Array.isArray(value) && value.length === 2 ? (
                            <>
                                <span className="text-zinc-500 line-through">{display(value[0])}</span>
                                <span className="mx-1 text-zinc-400">→</span>
                                <span>{display(value[1])}</span>
                            </>
                        ) : (
                            display(value)
                        )}
                    </dd>
                </div>
            ))}
        </dl>
    );
}

function display(value: unknown): string {
    if (value === null || value === undefined || value === '') return 'none';
    if (Array.isArray(value)) return value.length === 0 ? 'none' : value.map(display).join(', ');
    if (typeof value === 'boolean') return value ? 'yes' : 'no';
    if (typeof value === 'string' || typeof value === 'number') return String(value);
    return JSON.stringify(value);
}
