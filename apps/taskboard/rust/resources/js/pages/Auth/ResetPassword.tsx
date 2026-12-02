import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, InputError, TextInput } from '../../components/form';
import GuestLayout from '../../layouts/GuestLayout';

interface Props {
    token: string;
    email: string | null;
}

export default function ResetPassword({ token, email }: Props) {
    const form = useForm({ token, email: email ?? '', password: '', password_confirmation: '' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/reset-password', { onFinish: () => form.reset('password', 'password_confirmation') });
    };

    return (
        <GuestLayout title="Choose a new password">
            <form onSubmit={submit} className="flex flex-col gap-4">
                <Field label="Email" htmlFor="email" error={form.errors.email}>
                    <TextInput
                        id="email"
                        type="email"
                        autoComplete="email"
                        required
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                    />
                </Field>
                <Field label="New password" htmlFor="password" error={form.errors.password}>
                    <TextInput
                        id="password"
                        type="password"
                        autoComplete="new-password"
                        autoFocus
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
                <InputError message={form.errors.token} />
                <Button type="submit" disabled={form.processing}>
                    Reset password
                </Button>
                <p className="text-center text-sm text-zinc-500">
                    Link expired?{' '}
                    <Link href="/forgot-password" className="font-medium text-zinc-900 underline">
                        Request a new one
                    </Link>
                </p>
            </form>
        </GuestLayout>
    );
}
