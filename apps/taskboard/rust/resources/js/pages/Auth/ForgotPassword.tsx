import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, Field, TextInput } from '../../components/form';
import GuestLayout from '../../layouts/GuestLayout';

export default function ForgotPassword() {
    const form = useForm({ email: '' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/forgot-password');
    };

    return (
        <GuestLayout title="Reset your password">
            <form onSubmit={submit} className="flex flex-col gap-4">
                <p className="text-sm text-zinc-600">
                    Enter your email address and we will send you a link to choose a new password. The link expires in
                    60 minutes.
                </p>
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
                <Button type="submit" disabled={form.processing}>
                    Email reset link
                </Button>
                <p className="text-center text-sm text-zinc-500">
                    Remembered it?{' '}
                    <Link href="/login" className="font-medium text-zinc-900 underline">
                        Log in
                    </Link>
                </p>
            </form>
        </GuestLayout>
    );
}
