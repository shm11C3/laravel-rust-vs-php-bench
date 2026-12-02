import { router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Badge } from '../../components/badges';
import { Button, Field, Select, TextInput } from '../../components/form';
import { Card, ErrorBanner, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { firstError } from '../../lib/shared';
import type { UserProfile } from '../../types';

interface Props {
    user: UserProfile;
    timezones: string[];
}

const options = { preserveScroll: true };

export default function ProfileEdit({ user, timezones }: Props) {
    return (
        <AppLayout title="Profile">
            <PageHeader title="Profile" subtitle="Your name, email address, timezone and password." />
            <div className="grid max-w-3xl gap-6">
                <ProfileForm user={user} timezones={timezones} />
                <PasswordForm />
                <DeleteAccountForm />
            </div>
        </AppLayout>
    );
}

function ProfileForm({ user, timezones }: Props) {
    const form = useForm({ name: user.name, email: user.email, timezone: user.timezone });
    const [sending, setSending] = useState(false);
    const zones = timezones.includes(user.timezone) ? timezones : [user.timezone, ...timezones];

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put('/profile', options);
    };

    const resend = () => {
        router.post(
            '/email/verification-notification',
            {},
            { ...options, onStart: () => setSending(true), onFinish: () => setSending(false) },
        );
    };

    return (
        <Card title="Profile information">
            <form onSubmit={submit} className="grid gap-4 sm:grid-cols-2">
                <Field label="Name" htmlFor="name" error={form.errors.name}>
                    <TextInput
                        id="name"
                        autoComplete="name"
                        required
                        maxLength={100}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </Field>
                <Field label="Timezone" htmlFor="timezone" error={form.errors.timezone}>
                    <Select
                        id="timezone"
                        required
                        value={form.data.timezone}
                        onChange={(event) => form.setData('timezone', event.target.value)}
                    >
                        {zones.map((zone) => (
                            <option key={zone} value={zone}>
                                {zone}
                            </option>
                        ))}
                    </Select>
                </Field>
                <Field
                    label="Email"
                    htmlFor="email"
                    error={form.errors.email}
                    hint="Changing your email address asks you to verify the new one."
                    className="sm:col-span-2"
                >
                    <TextInput
                        id="email"
                        type="email"
                        autoComplete="email"
                        required
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                    />
                </Field>
                <div className="flex flex-wrap items-center gap-2 text-sm sm:col-span-2">
                    {user.email_verified_at ? (
                        <Badge tone="green">Email verified</Badge>
                    ) : (
                        <>
                            <Badge tone="amber">Email not verified</Badge>
                            <Button variant="secondary" size="sm" onClick={resend} disabled={sending}>
                                Resend verification email
                            </Button>
                        </>
                    )}
                </div>
                <div className="sm:col-span-2">
                    <Button type="submit" disabled={form.processing}>
                        Save profile
                    </Button>
                </div>
            </form>
        </Card>
    );
}

function PasswordForm() {
    const form = useForm({ current_password: '', password: '', password_confirmation: '' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put('/profile/password', { ...options, onFinish: () => form.reset() });
    };

    return (
        <Card title="Change password">
            <form onSubmit={submit} className="grid gap-4 sm:grid-cols-2">
                <Field
                    label="Current password"
                    htmlFor="current_password"
                    error={form.errors.current_password}
                    className="sm:col-span-2"
                >
                    <TextInput
                        id="current_password"
                        type="password"
                        autoComplete="current-password"
                        required
                        value={form.data.current_password}
                        onChange={(event) => form.setData('current_password', event.target.value)}
                    />
                </Field>
                <Field label="New password" htmlFor="new_password" error={form.errors.password}>
                    <TextInput
                        id="new_password"
                        type="password"
                        autoComplete="new-password"
                        required
                        minLength={8}
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />
                </Field>
                <Field
                    label="Confirm new password"
                    htmlFor="password_confirmation"
                    error={form.errors.password_confirmation}
                >
                    <TextInput
                        id="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        required
                        value={form.data.password_confirmation}
                        onChange={(event) => form.setData('password_confirmation', event.target.value)}
                    />
                </Field>
                <div className="sm:col-span-2">
                    <Button type="submit" disabled={form.processing}>
                        Change password
                    </Button>
                </div>
            </form>
        </Card>
    );
}

function DeleteAccountForm() {
    const form = useForm({ password: '' });
    const errors = form.errors as Record<string, unknown>;

    const submit = (event: FormEvent) => {
        event.preventDefault();
        if (!confirm('Delete your account? You will leave every organization. This cannot be undone.')) return;
        form.delete('/profile', { ...options, onFinish: () => form.reset() });
    };

    return (
        <Card title="Delete account" className="border-red-200">
            <ErrorBanner message={firstError(errors.account)} />
            <form onSubmit={submit} className="flex flex-col gap-4">
                <p className="text-sm text-zinc-600">
                    Your memberships are removed and tasks assigned to you become unassigned. If you are the only owner
                    of an organization, transfer ownership or delete the organization first.
                </p>
                <Field
                    label="Confirm with your password"
                    htmlFor="delete_password"
                    error={errors.password}
                    className="max-w-sm"
                >
                    <TextInput
                        id="delete_password"
                        type="password"
                        autoComplete="current-password"
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />
                </Field>
                <div>
                    <Button type="submit" variant="danger" disabled={form.processing}>
                        Delete account
                    </Button>
                </div>
            </form>
        </Card>
    );
}
