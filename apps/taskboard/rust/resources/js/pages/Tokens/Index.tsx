import { router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Badge } from '../../components/badges';
import { Button, Checkbox, Field, InputError, numberOrNull, TextInput } from '../../components/form';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDateTime, humanize } from '../../lib/format';
import { useFlashToken, useTimezone } from '../../lib/shared';
import { tokenAbilities, type ApiToken, type TokenAbility } from '../../types';

interface Props {
    tokens: ApiToken[];
}

interface TokenData {
    name: string;
    abilities: TokenAbility[];
    expires_in_days: number | null;
}

export default function TokensIndex({ tokens }: Props) {
    const timezone = useTimezone();
    const plaintext = useFlashToken();
    const form = useForm<TokenData>({ name: '', abilities: ['read'], expires_in_days: 30 });

    const toggleAbility = (ability: TokenAbility) =>
        form.setData(
            'abilities',
            form.data.abilities.includes(ability)
                ? form.data.abilities.filter((current) => current !== ability)
                : tokenAbilities.filter((current) => current === ability || form.data.abilities.includes(current)),
        );

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/settings/tokens', { preserveScroll: true, onSuccess: () => form.reset() });
    };

    const destroy = (token: ApiToken) => {
        if (confirm(`Delete the token "${token.name}"? Anything using it stops working.`)) {
            router.delete(`/settings/tokens/${token.id}`, { preserveScroll: true });
        }
    };

    return (
        <AppLayout title="API tokens">
            <PageHeader
                title="API tokens"
                subtitle="Personal access tokens for the JSON API. Send them as Authorization: Bearer <token>."
            />
            {plaintext && <NewToken key={plaintext} token={plaintext} />}
            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    {tokens.length === 0 ? (
                        <EmptyState>No tokens yet.</EmptyState>
                    ) : (
                        <Table head={['Name', 'Abilities', 'Last used', 'Expires', 'Created', '']}>
                            {tokens.map((token) => (
                                <tr key={token.id}>
                                    <Td className="font-medium">{token.name}</Td>
                                    <Td>
                                        <span className="inline-flex gap-1">
                                            {token.abilities.map((ability) => (
                                                <Badge key={ability} tone={ability === 'write' ? 'amber' : 'blue'}>
                                                    {humanize(ability)}
                                                </Badge>
                                            ))}
                                        </span>
                                    </Td>
                                    <Td className="text-zinc-500">
                                        {token.last_used_at ? formatDateTime(token.last_used_at, timezone) : 'Never'}
                                    </Td>
                                    <Td className="text-zinc-500">
                                        {token.expires_at ? formatDateTime(token.expires_at, timezone) : 'Never'}
                                    </Td>
                                    <Td className="text-zinc-500">{formatDateTime(token.created_at, timezone)}</Td>
                                    <Td className="text-right">
                                        <Button variant="danger" size="sm" onClick={() => destroy(token)}>
                                            Delete
                                        </Button>
                                    </Td>
                                </tr>
                            ))}
                        </Table>
                    )}
                </Card>
                <Card title="New token">
                    <form onSubmit={submit} className="flex flex-col gap-3">
                        <Field label="Name" htmlFor="token-name" error={form.errors.name}>
                            <TextInput
                                id="token-name"
                                required
                                maxLength={50}
                                placeholder="CI, laptop script…"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                            />
                        </Field>
                        <fieldset>
                            <legend className="mb-1 text-xs font-medium text-zinc-700">Abilities</legend>
                            <div className="flex gap-4">
                                {tokenAbilities.map((ability) => (
                                    <Checkbox
                                        key={ability}
                                        label={humanize(ability)}
                                        checked={form.data.abilities.includes(ability)}
                                        onChange={() => toggleAbility(ability)}
                                    />
                                ))}
                            </div>
                            <InputError message={form.errors.abilities} />
                        </fieldset>
                        <Field
                            label="Expires in (days)"
                            htmlFor="token-expires"
                            error={form.errors.expires_in_days}
                            hint="1-365. Leave empty for a token that never expires."
                        >
                            <TextInput
                                id="token-expires"
                                type="number"
                                min={1}
                                max={365}
                                value={form.data.expires_in_days ?? ''}
                                onChange={(event) => form.setData('expires_in_days', numberOrNull(event.target.value))}
                            />
                        </Field>
                        <Button type="submit" disabled={form.processing || form.data.abilities.length === 0}>
                            Create token
                        </Button>
                    </form>
                </Card>
            </div>
        </AppLayout>
    );
}

function NewToken({ token }: { token: string }) {
    const [copied, setCopied] = useState(false);

    const copy = () => {
        void navigator.clipboard.writeText(token).then(() => setCopied(true));
    };

    return (
        <div className="mb-6 rounded-md border border-amber-200 bg-amber-50 p-4">
            <p className="mb-2 text-sm font-medium text-amber-900">
                Copy your new token now. It will not be shown again.
            </p>
            <div className="flex flex-wrap items-center gap-2">
                <code className="min-w-0 flex-1 rounded border border-amber-200 bg-white px-3 py-1.5 font-mono text-sm break-all">
                    {token}
                </code>
                <Button variant="secondary" onClick={copy}>
                    {copied ? 'Copied' : 'Copy'}
                </Button>
            </div>
        </div>
    );
}
