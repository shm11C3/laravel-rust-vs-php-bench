import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button, buttonClass, Field, Select, TextInput } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import { plans, type Organization, type Plan } from '../../types';

interface Props {
    organization: Organization;
}

export default function OrganizationsEdit({ organization }: Props) {
    const form = useForm({ name: organization.name, plan: organization.plan });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/organizations/${organization.id}`);
    };

    return (
        <AppLayout title={`Edit ${organization.name}`}>
            <OrganizationNav organization={organization} current="overview" />
            <PageHeader title="Edit organization" subtitle={`Slug: ${organization.slug}`} />
            <Card className="max-w-xl">
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <Field label="Name" htmlFor="name" error={form.errors.name}>
                        <TextInput
                            id="name"
                            required
                            maxLength={100}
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
                            Save
                        </Button>
                        <Link href={`/organizations/${organization.id}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
