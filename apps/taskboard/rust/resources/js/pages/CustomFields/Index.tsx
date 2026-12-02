import { router, useForm, type InertiaFormProps } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Badge } from '../../components/badges';
import { Button, Checkbox, Field, InputError, Select, TextInput } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader, Table, Td } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import { firstError } from '../../lib/shared';
import { customFieldKinds, type CustomField, type CustomFieldKind, type Project } from '../../types';

interface Props {
    project: Project;
    fields: CustomField[];
    can?: { manage: boolean };
}

interface FieldData {
    name: string;
    kind: CustomFieldKind;
    options: string[];
    required: boolean;
}

function fieldData(field?: CustomField): FieldData {
    return {
        name: field?.name ?? '',
        kind: field?.kind ?? 'text',
        options: field?.options ?? [],
        required: field?.required ?? false,
    };
}

/** Options only mean something for select fields; blank rows are editing leftovers. */
function optionsFor(data: FieldData): string[] | null {
    if (data.kind !== 'select') return null;
    return data.options.map((option) => option.trim()).filter((option) => option !== '');
}

const options = { preserveScroll: true };

export default function CustomFieldsIndex({ project, fields, can }: Props) {
    const writable = (can?.manage ?? true) && !project.archived_at;
    const form = useForm<FieldData>(fieldData());

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform((data) => ({ ...data, options: optionsFor(data) }));
        form.post(`/projects/${project.id}/custom-fields`, { ...options, onSuccess: () => form.reset() });
    };

    return (
        <AppLayout title={`Custom fields - ${project.name}`}>
            <ProjectNav project={project} current="custom-fields" />
            <PageHeader
                title="Custom fields"
                subtitle="Extra values every task in this project can carry. A field's kind is fixed once it exists."
            />
            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    {fields.length === 0 ? (
                        <EmptyState>No custom fields yet.</EmptyState>
                    ) : (
                        <Table head={['Name', 'Kind', 'Options', '']}>
                            {fields.map((field) => (
                                <FieldRow key={field.id} field={field} writable={writable} />
                            ))}
                        </Table>
                    )}
                </Card>
                {writable && (
                    <Card title="New custom field">
                        <form onSubmit={submit} className="flex flex-col gap-3">
                            <FieldInputs form={form} idPrefix="new" kindEditable />
                            <Button type="submit" disabled={form.processing}>
                                Create field
                            </Button>
                        </form>
                    </Card>
                )}
            </div>
        </AppLayout>
    );
}

function FieldRow({ field, writable }: { field: CustomField; writable: boolean }) {
    const [editing, setEditing] = useState(false);
    const form = useForm<FieldData>(fieldData(field));

    const startEditing = () => {
        form.setData(fieldData(field));
        form.clearErrors();
        setEditing(true);
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform((data) => ({ name: data.name, options: optionsFor(data), required: data.required }));
        form.put(`/custom-fields/${field.id}`, { ...options, onSuccess: () => setEditing(false) });
    };

    const destroy = () => {
        if (confirm(`Delete the field "${field.name}"? Its value is removed from every task.`)) {
            router.delete(`/custom-fields/${field.id}`, options);
        }
    };

    if (editing) {
        return (
            <tr>
                <Td className="py-3" colSpan={4}>
                    <form onSubmit={submit} className="flex flex-col gap-3">
                        {field.kind === 'select' && (
                            <p className="text-xs text-amber-700">
                                Removing an option clears it from the tasks that use it.
                            </p>
                        )}
                        <FieldInputs form={form} idPrefix={`field-${field.id}`} />
                        <div className="flex gap-2">
                            <Button type="submit" size="sm" disabled={form.processing}>
                                Save
                            </Button>
                            <Button variant="ghost" size="sm" onClick={() => setEditing(false)}>
                                Cancel
                            </Button>
                        </div>
                    </form>
                </Td>
            </tr>
        );
    }

    return (
        <tr>
            <Td>
                <span className="font-medium">{field.name}</span>
                {field.required && (
                    <span className="ml-2">
                        <Badge tone="amber">Required</Badge>
                    </span>
                )}
            </Td>
            <Td>
                <Badge>{humanize(field.kind)}</Badge>
            </Td>
            <Td className="text-xs text-zinc-500">
                {field.kind === 'select' ? (field.options ?? []).join(', ') : '—'}
            </Td>
            <Td className="text-right whitespace-nowrap">
                {writable && (
                    <span className="inline-flex gap-1">
                        <Button variant="ghost" size="sm" onClick={startEditing}>
                            Edit
                        </Button>
                        <Button variant="danger" size="sm" onClick={destroy}>
                            Delete
                        </Button>
                    </span>
                )}
            </Td>
        </tr>
    );
}

interface FieldInputsProps {
    form: InertiaFormProps<FieldData>;
    idPrefix: string;
    kindEditable?: boolean;
}

function FieldInputs({ form, idPrefix, kindEditable = false }: FieldInputsProps) {
    const errors = form.errors as Record<string, string | undefined>;
    const id = (name: string) => `${idPrefix}-${name}`;

    const setOption = (index: number, value: string) =>
        form.setData(
            'options',
            form.data.options.map((option, current) => (current === index ? value : option)),
        );

    const removeOption = (index: number) =>
        form.setData(
            'options',
            form.data.options.filter((_, current) => current !== index),
        );

    const changeKind = (kind: CustomFieldKind) => {
        form.setData((data) => ({
            ...data,
            kind,
            options: kind === 'select' && data.options.length === 0 ? [''] : data.options,
        }));
    };

    return (
        <>
            <Field label="Name" htmlFor={id('name')} error={errors.name}>
                <TextInput
                    id={id('name')}
                    required
                    maxLength={50}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </Field>
            {kindEditable && (
                <Field label="Kind" htmlFor={id('kind')} error={errors.kind}>
                    <Select
                        id={id('kind')}
                        value={form.data.kind}
                        onChange={(event) => changeKind(event.target.value as CustomFieldKind)}
                    >
                        {customFieldKinds.map((kind) => (
                            <option key={kind} value={kind}>
                                {humanize(kind)}
                            </option>
                        ))}
                    </Select>
                </Field>
            )}
            {form.data.kind === 'select' && (
                <fieldset>
                    <legend className="mb-1 text-xs font-medium text-zinc-700">Options</legend>
                    <ol className="flex flex-col gap-2">
                        {form.data.options.map((option, index) => (
                            <li key={index}>
                                <div className="flex gap-2">
                                    <TextInput
                                        aria-label={`Option ${index + 1}`}
                                        maxLength={50}
                                        value={option}
                                        onChange={(event) => setOption(index, event.target.value)}
                                    />
                                    <Button variant="ghost" size="sm" onClick={() => removeOption(index)}>
                                        Remove
                                    </Button>
                                </div>
                                <InputError message={errors[`options.${index}`]} />
                            </li>
                        ))}
                    </ol>
                    {form.data.options.length < 50 && (
                        <Button
                            variant="secondary"
                            size="sm"
                            className="mt-2"
                            onClick={() => form.setData('options', [...form.data.options, ''])}
                        >
                            Add option
                        </Button>
                    )}
                    <InputError message={firstError(errors.options)} />
                </fieldset>
            )}
            <div>
                <Checkbox
                    label="Required on every task"
                    checked={form.data.required}
                    onChange={(event) => form.setData('required', event.target.checked)}
                />
                <InputError message={errors.required} />
            </div>
        </>
    );
}
