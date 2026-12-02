import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, buttonClass, Field, Select, TextInput } from '../../components/form';
import { Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import { plans, type Plan } from '../../types';

export default function OrganizationsCreate() {
    const form = useForm({ name: '', plan: 'free' as Plan });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/organizations');
    };

    return (
        <AppLayout title="New organization">
            <PageHeader title="New organization" />
            <Card className="max-w-xl">
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <Field label="Name" htmlFor="name" error={form.errors.name}>
                        <TextInput
                            id="name"
                            required
                            maxLength={100}
                            autoFocus
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                        />
                    </Field>
                    <Field label="Plan" htmlFor="plan" error={form.errors.plan}>
                        <Select
                            id="plan"
                            value={form.data.plan}
                            onChange={(event) => form.setData('plan', event.target.value as Plan)}
                        >
                            {plans.map((plan) => (
                                <option key={plan} value={plan}>
                                    {humanize(plan)}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <div className="flex gap-2">
                        <Button type="submit" disabled={form.processing}>
                            Create organization
                        </Button>
                        <Link href="/organizations" className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
