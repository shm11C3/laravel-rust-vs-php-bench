import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, TextInput } from '../../components/form';
import GuestLayout from '../../layouts/GuestLayout';

export default function Register() {
    const form = useForm(() => ({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
        timezone: Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC',
    }));

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/register', { onFinish: () => form.reset('password', 'password_confirmation') });
    };

    return (
        <GuestLayout title="Create an account">
            <form onSubmit={submit} className="flex flex-col gap-4">
                <Field label="Name" htmlFor="name" error={form.errors.name}>
                    <TextInput
                        id="name"
                        autoComplete="name"
                        autoFocus
                        required
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </Field>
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
                <Field label="Password" htmlFor="password" error={form.errors.password}>
                    <TextInput
                        id="password"
                        type="password"
                        autoComplete="new-password"
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />
                </Field>
                <Field
                    label="Confirm password"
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
                <Field label="Timezone" htmlFor="timezone" error={form.errors.timezone}>
                    <TextInput
                        id="timezone"
                        value={form.data.timezone}
                        onChange={(event) => form.setData('timezone', event.target.value)}
                    />
                </Field>
                <Button type="submit" disabled={form.processing}>
                    Register
                </Button>
                <p className="text-center text-sm text-zinc-500">
                    Already registered?{' '}
                    <Link href="/login" className="font-medium text-zinc-900 underline">
                        Log in
                    </Link>
                </p>
            </form>
        </GuestLayout>
    );
}
