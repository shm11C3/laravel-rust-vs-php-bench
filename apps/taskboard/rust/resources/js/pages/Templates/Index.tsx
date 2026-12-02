import { router, useForm, type InertiaFormProps } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { Labels, LabelChip, PriorityBadge } from '../../components/badges';
import { Button, Field, InputError, numberOrNull, Select, TextArea, TextInput } from '../../components/form';
import { ProjectNav } from '../../components/nav';
import { Card, EmptyState, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatMinutes, humanize } from '../../lib/format';
import { firstError } from '../../lib/shared';
import { priorities, type LabelRef, type Priority, type Project, type TaskTemplate } from '../../types';

interface Props {
    project: Project;
    templates: TaskTemplate[];
    labels: LabelRef[];
}

interface TemplateData {
    name: string;
    title: string;
    description: string | null;
    priority: Priority;
    estimate_minutes: number | null;
    label_ids: number[];
    checklist: string[];
}

function templateData(template?: TaskTemplate): TemplateData {
    return {
        name: template?.name ?? '',
        title: template?.title ?? '',
        description: template?.description ?? null,
        priority: template?.priority ?? 'none',
        estimate_minutes: template?.estimate_minutes ?? null,
        label_ids: template?.label_ids ?? [],
        checklist: template?.checklist ?? [],
    };
}

/** Blank checklist rows are editing leftovers, not items. */
const withoutBlankItems = (data: TemplateData): TemplateData => ({
    ...data,
    checklist: data.checklist.map((item) => item.trim()).filter((item) => item !== ''),
});

const options = { preserveScroll: true };

export default function TemplatesIndex({ project, templates, labels }: Props) {
    const writable = !project.archived_at;
    const form = useForm<TemplateData>(templateData());

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform(withoutBlankItems);
        form.post(`/projects/${project.id}/templates`, { ...options, onSuccess: () => form.reset() });
    };

    return (
        <AppLayout title={`Templates - ${project.name}`}>
            <ProjectNav project={project} current="templates" />
            <PageHeader title="Task templates" subtitle="Reusable starting points for tasks you create often." />
            <div className="grid gap-6 lg:grid-cols-3">
                <div className="flex flex-col gap-4 lg:col-span-2">
                    {templates.length === 0 && (
                        <Card>
                            <EmptyState>No templates yet.</EmptyState>
                        </Card>
                    )}
                    {templates.map((template) => (
                        <TemplateCard key={template.id} template={template} labels={labels} writable={writable} />
                    ))}
                </div>
                {writable && (
                    <Card title="New template">
                        <form onSubmit={submit} className="flex flex-col gap-3">
                            <TemplateFields form={form} labels={labels} idPrefix="new-template" />
                            <Button type="submit" disabled={form.processing}>
                                Create template
                            </Button>
                        </form>
                    </Card>
                )}
            </div>
        </AppLayout>
    );
}

interface TemplateCardProps {
    template: TaskTemplate;
    labels: LabelRef[];
    writable: boolean;
}

function TemplateCard({ template, labels, writable }: TemplateCardProps) {
    const [editing, setEditing] = useState(false);
    const [creating, setCreating] = useState(false);
    const form = useForm<TemplateData>(templateData(template));
    const templateLabels = labels.filter((label) => template.label_ids.includes(label.id));

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.transform(withoutBlankItems);
        form.put(`/templates/${template.id}`, { ...options, onSuccess: () => setEditing(false) });
    };

    const startEditing = () => {
        form.setData(templateData(template));
        form.clearErrors();
        setEditing(true);
    };

    const createTask = () => {
        router.post(
            `/templates/${template.id}/tasks`,
            {},
            { onStart: () => setCreating(true), onFinish: () => setCreating(false) },
        );
    };

    const destroy = () => {
        if (confirm(`Delete the template "${template.name}"?`)) {
            router.delete(`/templates/${template.id}`, options);
        }
    };

    return (
        <Card
            title={template.name}
            actions={
                writable &&
                !editing && (
                    <span className="flex gap-1">
                        <Button size="sm" onClick={createTask} disabled={creating}>
                            Create task
                        </Button>
                        <Button variant="ghost" size="sm" onClick={startEditing}>
                            Edit
                        </Button>
                        <Button variant="danger" size="sm" onClick={destroy}>
                            Delete
                        </Button>
                    </span>
                )
            }
        >
            {editing ? (
                <form onSubmit={submit} className="flex flex-col gap-3">
                    <TemplateFields form={form} labels={labels} idPrefix={`template-${template.id}`} />
                    <div className="flex gap-2">
                        <Button type="submit" size="sm" disabled={form.processing}>
                            Save
                        </Button>
                        <Button variant="ghost" size="sm" onClick={() => setEditing(false)}>
                            Cancel
                        </Button>
                    </div>
                </form>
            ) : (
                <div className="flex flex-col gap-2 text-sm">
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="font-medium">{template.title}</span>
                        <PriorityBadge priority={template.priority} />
                        <Labels labels={templateLabels} />
                        {template.estimate_minutes !== null && (
                            <span className="text-xs text-zinc-500">
                                Estimate {formatMinutes(template.estimate_minutes)}
                            </span>
                        )}
                    </div>
                    {template.description && (
                        <p className="whitespace-pre-line text-zinc-600">{template.description}</p>
                    )}
                    {template.checklist.length > 0 && (
                        <ul className="list-inside list-disc text-zinc-600">
                            {template.checklist.map((item, index) => (
                                <li key={index}>{item}</li>
                            ))}
                        </ul>
                    )}
                </div>
            )}
        </Card>
    );
}

interface TemplateFieldsProps {
    form: InertiaFormProps<TemplateData>;
    labels: LabelRef[];
    idPrefix: string;
}

function TemplateFields({ form, labels, idPrefix }: TemplateFieldsProps) {
    const errors = form.errors as Record<string, string | undefined>;
    const id = (field: string) => `${idPrefix}-${field}`;

    const toggleLabel = (labelId: number) =>
        form.setData(
            'label_ids',
            form.data.label_ids.includes(labelId)
                ? form.data.label_ids.filter((current) => current !== labelId)
                : [...form.data.label_ids, labelId],
        );

    const setItem = (index: number, value: string) =>
        form.setData(
            'checklist',
            form.data.checklist.map((item, current) => (current === index ? value : item)),
        );

    const removeItem = (index: number) =>
        form.setData(
            'checklist',
            form.data.checklist.filter((_, current) => current !== index),
        );

    return (
        <div className="grid gap-3 sm:grid-cols-2">
            <Field label="Template name" htmlFor={id('name')} error={errors.name} className="sm:col-span-2">
                <TextInput
                    id={id('name')}
                    required
                    maxLength={50}
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
            </Field>
            <Field label="Task title" htmlFor={id('title')} error={errors.title} className="sm:col-span-2">
                <TextInput
                    id={id('title')}
                    required
                    maxLength={200}
                    value={form.data.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                />
            </Field>
            <Field label="Description" htmlFor={id('description')} error={errors.description} className="sm:col-span-2">
                <TextArea
                    id={id('description')}
                    rows={3}
                    value={form.data.description ?? ''}
                    onChange={(event) => form.setData('description', event.target.value || null)}
                />
            </Field>
            <Field label="Priority" htmlFor={id('priority')} error={errors.priority}>
                <Select
                    id={id('priority')}
                    value={form.data.priority}
                    onChange={(event) => form.setData('priority', event.target.value as Priority)}
                >
                    {priorities.map((priority) => (
                        <option key={priority} value={priority}>
                            {humanize(priority)}
                        </option>
                    ))}
                </Select>
            </Field>
            <Field label="Estimate (minutes)" htmlFor={id('estimate')} error={errors.estimate_minutes}>
                <TextInput
                    id={id('estimate')}
                    type="number"
                    min={1}
                    max={100000}
                    value={form.data.estimate_minutes ?? ''}
                    onChange={(event) => form.setData('estimate_minutes', numberOrNull(event.target.value))}
                />
            </Field>
            {labels.length > 0 && (
                <fieldset className="sm:col-span-2">
                    <legend className="mb-1 text-xs font-medium text-zinc-700">Labels</legend>
                    <div className="flex flex-wrap gap-3">
                        {labels.map((label) => (
                            <label key={label.id} className="inline-flex items-center gap-1.5">
                                <input
                                    type="checkbox"
                                    className="size-4 rounded border-zinc-300"
                                    checked={form.data.label_ids.includes(label.id)}
                                    onChange={() => toggleLabel(label.id)}
                                />
                                <LabelChip label={label} />
                            </label>
                        ))}
                    </div>
                    <InputError message={errors.label_ids} />
                </fieldset>
            )}
            <fieldset className="sm:col-span-2">
                <legend className="mb-1 text-xs font-medium text-zinc-700">Checklist</legend>
                <ol className="flex flex-col gap-2">
                    {form.data.checklist.map((item, index) => (
                        <li key={index}>
                            <div className="flex gap-2">
                                <TextInput
                                    aria-label={`Checklist item ${index + 1}`}
                                    maxLength={500}
                                    value={item}
                                    onChange={(event) => setItem(index, event.target.value)}
                                />
                                <Button variant="ghost" size="sm" onClick={() => removeItem(index)}>
                                    Remove
                                </Button>
                            </div>
                            <InputError message={errors[`checklist.${index}`]} />
                        </li>
                    ))}
                </ol>
                {form.data.checklist.length < 50 && (
                    <Button
                        variant="secondary"
                        size="sm"
                        className="mt-2"
                        onClick={() => form.setData('checklist', [...form.data.checklist, ''])}
                    >
                        Add item
                    </Button>
                )}
                <InputError message={firstError(errors.checklist)} />
            </fieldset>
        </div>
    );
}
