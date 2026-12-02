import type { InertiaFormProps } from '@inertiajs/react';

import type { Milestone } from '../types';
import { Field, TextArea, TextInput } from './form';

export interface MilestoneData {
    name: string;
    description: string | null;
    starts_on: string | null;
    due_on: string | null;
}

export function milestoneData(milestone?: Milestone): MilestoneData {
    return {
        name: milestone?.name ?? '',
        description: milestone?.description ?? null,
        starts_on: milestone?.starts_on ?? null,
        due_on: milestone?.due_on ?? null,
    };
}

/** The fields that both creating and editing a milestone accept. */
export default function MilestoneFields({
    form,
    idPrefix,
}: {
    form: InertiaFormProps<MilestoneData>;
    idPrefix: string;
}) {
    return (
        <div className="grid gap-3 sm:grid-cols-2">
            <Field label="Name" htmlFor={`${idPrefix}-name`} error={form.errors.name} className="sm:col-span-2">
                <TextInput
                    id={`${idPrefix}-name`}
                    required
                    maxLength={100}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </Field>
            <Field
                label="Description"
                htmlFor={`${idPrefix}-description`}
                error={form.errors.description}
                className="sm:col-span-2"
            >
                <TextArea
                    id={`${idPrefix}-description`}
                    rows={3}
                    maxLength={2000}
                    value={form.data.description ?? ''}
                    onChange={(event) => form.setData('description', event.target.value || null)}
                />
            </Field>
            <Field label="Starts on" htmlFor={`${idPrefix}-starts-on`} error={form.errors.starts_on}>
                <TextInput
                    id={`${idPrefix}-starts-on`}
                    type="date"
                    value={form.data.starts_on ?? ''}
                    onChange={(event) => form.setData('starts_on', event.target.value || null)}
                />
            </Field>
            <Field label="Due on" htmlFor={`${idPrefix}-due-on`} error={form.errors.due_on}>
                <TextInput
                    id={`${idPrefix}-due-on`}
                    type="date"
                    min={form.data.starts_on ?? undefined}
                    value={form.data.due_on ?? ''}
                    onChange={(event) => form.setData('due_on', event.target.value || null)}
                />
            </Field>
        </div>
    );
}
