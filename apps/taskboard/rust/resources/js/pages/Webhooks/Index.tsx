import { router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Badge } from '../../components/badges';
import { Button, Checkbox, Field, InputError, TextInput } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime } from '../../lib/format';
import { useTimezone } from '../../lib/shared';
import { webhookEvents, type OrganizationRef, type Webhook } from '../../types';

interface Props {
    organization: OrganizationRef;
    webhooks: Webhook[];
}

export default function WebhooksIndex({ organization, webhooks }: Props) {
    const form = useForm({ url: '', events: [] as string[], enabled: true });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(`/organizations/${organization.id}/webhooks`, {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    };

    return (
        <AppLayout title={`Webhooks - ${organization.name}`}>
            <OrganizationNav organization={organization} current="webhooks" />
            <PageHeader
                title="Webhooks"
                subtitle="Each delivery is signed with an X-Taskboard-Signature HMAC-SHA256 header."
            />
            <div className="grid gap-6 xl:grid-cols-3">
                <div className="flex flex-col gap-4 xl:col-span-2">
                    {webhooks.length === 0 && (
                        <Card>
                            <EmptyState>No webhooks yet.</EmptyState>
                        </Card>
                    )}
                    {webhooks.map((webhook) => (
                        <WebhookCard key={webhook.id} webhook={webhook} />
                    ))}
                </div>
                <Card title="New webhook">
                    <form onSubmit={submit} className="flex flex-col gap-3">
                        <Field label="Payload URL" htmlFor="url" error={form.errors.url}>
                            <TextInput
                                id="url"
                                type="url"
                                required
                                maxLength={2000}
                                placeholder="https://example.com/hooks/taskboard"
                                value={form.data.url}
                                onChange={(event) => form.setData('url', event.target.value)}
                            />
                        </Field>
                        <EventChoices
                            value={form.data.events}
                            onChange={(events) => form.setData('events', events)}
                            error={form.errors.events}
                        />
                        <Checkbox
                            label="Enabled"
                            checked={form.data.enabled}
                            onChange={(event) => form.setData('enabled', event.target.checked)}
                        />
                        <Button type="submit" disabled={form.processing}>
                            Create webhook
                        </Button>
                    </form>
                </Card>
            </div>
        </AppLayout>
    );
}

function WebhookCard({ webhook }: { webhook: Webhook }) {
    const timezone = useTimezone();
    const [editing, setEditing] = useState(false);
    const form = useForm({ url: webhook.url, events: webhook.events, enabled: webhook.enabled, rotate_secret: false });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/webhooks/${webhook.id}`, {
            preserveScroll: true,
            onSuccess: () => {
                setEditing(false);
                form.setData('rotate_secret', false);
            },
        });
    };

    const destroy = () => {
        if (confirm(`Delete the webhook for ${webhook.url}?`)) {
            router.delete(`/webhooks/${webhook.id}`, { preserveScroll: true });
        }
    };

    return (
        <Card
            title={
                <span className="inline-flex flex-wrap items-center gap-2 break-all">
                    {webhook.url}
                    <Badge tone={webhook.enabled ? 'green' : 'gray'}>{webhook.enabled ? 'Enabled' : 'Disabled'}</Badge>
                </span>
            }
            actions={
                !editing && (
                    <span className="flex gap-1">
                        <Button variant="ghost" size="sm" onClick={() => setEditing(true)}>
                            Edit
                        </Button>
                        <Button variant="danger" size="sm" onClick={destroy}>
                            Delete
                        </Button>
                    </span>
                )
            }
        >
            {editing ? (
                <form onSubmit={submit} className="flex flex-col gap-3">
                    <Field label="Payload URL" error={form.errors.url}>
                        <TextInput
                            type="url"
                            required
                            maxLength={2000}
                            value={form.data.url}
                            onChange={(event) => form.setData('url', event.target.value)}
                        />
                    </Field>
                    <EventChoices
                        value={form.data.events}
                        onChange={(events) => form.setData('events', events)}
                        error={form.errors.events}
                    />
                    <Checkbox
                        label="Enabled"
                        checked={form.data.enabled}
                        onChange={(event) => form.setData('enabled', event.target.checked)}
                    />
                    <Checkbox
                        label="Generate a new signing secret"
                        checked={form.data.rotate_secret}
                        onChange={(event) => form.setData('rotate_secret', event.target.checked)}
                    />
                    <div className="flex gap-2">
                        <Button type="submit" size="sm" disabled={form.processing}>
                            Save
                        </Button>
                        <Button variant="ghost" size="sm" onClick={() => setEditing(false)}>
                            Cancel
                        </Button>
                    </div>
                </form>
            ) : (
                <>
                    <div className="mb-3 flex flex-wrap gap-1">
                        {webhook.events.map((event) => (
                            <Badge key={event} tone="blue">
                                {event}
                            </Badge>
                        ))}
                    </div>
                    <p className="mb-2 text-xs text-zinc-500">
                        Last delivered:{' '}
                        {webhook.last_delivered_at ? formatDateTime(webhook.last_delivered_at, timezone) : 'never'}
                    </p>
                    {webhook.recent_deliveries.length === 0 ? (
                        <p className="text-sm text-zinc-400">No deliveries yet.</p>
                    ) : (
                        <Table head={['Event', 'Status', 'Attempted', 'Result']}>
                            {webhook.recent_deliveries.map((delivery) => (
                                <tr key={delivery.id}>
                                    <Td className="font-mono text-xs">{delivery.event}</Td>
                                    <Td>{delivery.status_code ?? '—'}</Td>
                                    <Td className="text-zinc-500">{formatDateTime(delivery.attempted_at, timezone)}</Td>
                                    <Td>
                                        <Badge tone={delivery.succeeded ? 'green' : 'red'}>
                                            {delivery.succeeded ? 'Succeeded' : 'Failed'}
                                        </Badge>
                                    </Td>
                                </tr>
                            ))}
                        </Table>
                    )}
                </>
            )}
        </Card>
    );
}

function EventChoices({
    value,
    onChange,
    error,
}: {
    value: string[];
    onChange: (events: string[]) => void;
    error?: string;
}) {
    return (
        <fieldset>
            <legend className="mb-1 text-xs font-medium text-zinc-700">Events</legend>
            <div className="grid grid-cols-2 gap-1">
                {webhookEvents.map((event) => (
                    <Checkbox
                        key={event}
                        label={<span className="font-mono text-xs">{event}</span>}
                        checked={value.includes(event)}
                        onChange={(change) =>
                            onChange(change.target.checked ? [...value, event] : value.filter((name) => name !== event))
                        }
                    />
                ))}
            </div>
            <InputError message={error} />
        </fieldset>
    );
}
