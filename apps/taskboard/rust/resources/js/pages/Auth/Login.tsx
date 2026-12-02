import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Checkbox, Field, TextInput } from '../../components/form';
import GuestLayout from '../../layouts/GuestLayout';

export default function Login() {
    const form = useForm({ email: '', password: '', remember: false });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/login', { onFinish: () => form.reset('password') });
    };

    return (
        <GuestLayout title="Log in">
            <form onSubmit={submit} className="flex flex-col gap-4">
                <Field label="Email" htmlFor="email" error={form.errors.email}>
                    <TextInput
                        id="email"
                        type="email"
                        autoComplete="email"
                        autoFocus
                        required
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                    />
                </Field>
                <Field label="Password" htmlFor="password" error={form.errors.password}>
                    <TextInput
                        id="password"
                        type="password"
                        autoComplete="current-password"
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />
                </Field>
                <div className="flex items-center justify-between gap-2">
                    <Checkbox
                        label="Remember me"
                        checked={form.data.remember}
                        onChange={(event) => form.setData('remember', event.target.checked)}
                    />
                    <Link href="/forgot-password" className="text-sm text-zinc-600 underline hover:text-zinc-900">
                        Forgot password?
                    </Link>
                </div>
                <Button type="submit" disabled={form.processing}>
                    Log in
                </Button>
                <p className="text-center text-sm text-zinc-500">
                    No account?{' '}
                    <Link href="/register" className="font-medium text-zinc-900 underline">
                        Register
                    </Link>
                </p>
            </form>
        </GuestLayout>
    );
}
