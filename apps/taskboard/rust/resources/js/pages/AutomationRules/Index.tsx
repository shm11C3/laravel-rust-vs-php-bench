import { router, useForm } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { Badge } from '../../components/badges';
import { Button, Checkbox, Field, InputError, numberOrNull, Select, TextArea, TextInput } from '../../components/form';
import { OrganizationNav } from '../../components/nav';
import { Card, EmptyState, PageHeader } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { humanize } from '../../lib/format';
import {
    actionTypes,
    automationTriggers,
    conditionFields,
    conditionOperators,
    priorities,
    type ActionType,
    type AutomationRule,
    type AutomationTrigger,
    type ConditionField,
    type ConditionOperator,
    type LabelRef,
    type OrganizationRef,
    type RuleAction,
    type RuleCondition,
    type RuleValue,
    type UserRef,
} from '../../types';

interface RuleProject {
    id: number;
    name: string;
    columns: { id: number; name: string }[];
    labels: LabelRef[];
}

interface Props {
    organization: OrganizationRef;
    rules: AutomationRule[];
    projects: RuleProject[];
    members: UserRef[];
}

interface RuleData {
    project_id: number | null;
    name: string;
    trigger: AutomationTrigger;
    conditions: RuleCondition[];
    actions: RuleAction[];
    enabled: boolean;
}

/** What a condition field or an action type compares against or sets. */
type ValueKind = 'priority' | 'label' | 'column' | 'assignee' | 'comment';

const actionKinds: Record<ActionType, ValueKind> = {
    set_assignee: 'assignee',
    add_label: 'label',
    set_priority: 'priority',
    move_to_column: 'column',
    post_comment: 'comment',
};

const defaultValue = (kind: ValueKind): RuleValue => (kind === 'priority' ? 'none' : kind === 'comment' ? '' : null);

function ruleData(rule: AutomationRule | null, projects: RuleProject[]): RuleData {
    return {
        project_id: rule?.project_id ?? projects[0]?.id ?? null,
        name: rule?.name ?? '',
        trigger: rule?.trigger ?? 'task_created',
        conditions: rule?.conditions ?? [],
        actions: rule?.actions ?? [{ type: 'set_priority', value: 'high' }],
        enabled: rule?.enabled ?? true,
    };
}

export default function AutomationRulesIndex({ organization, rules, projects, members }: Props) {
    const [editing, setEditing] = useState<number | null>(null);

    const toggle = (rule: AutomationRule) => {
        router.put(
            `/automation-rules/${rule.id}`,
            { ...ruleData(rule, projects), enabled: !rule.enabled },
            { preserveScroll: true },
        );
    };

    const destroy = (rule: AutomationRule) => {
        if (confirm(`Delete the rule "${rule.name}"?`)) {
            router.delete(`/automation-rules/${rule.id}`, { preserveScroll: true });
        }
    };

    return (
        <AppLayout title={`Automation - ${organization.name}`}>
            <OrganizationNav organization={organization} current="automation" />
            <PageHeader
                title="Automation rules"
                subtitle="Rules run in order when a task event matches every condition."
            />
            <div className="grid gap-6 xl:grid-cols-2">
                <div className="flex flex-col gap-4">
                    {rules.length === 0 && (
                        <Card>
                            <EmptyState>No automation rules yet.</EmptyState>
                        </Card>
                    )}
                    {rules.map((rule) =>
                        editing === rule.id ? (
                            <Card key={rule.id} title={`Edit "${rule.name}"`}>
                                <RuleForm
                                    rule={rule}
                                    organization={organization}
                                    projects={projects}
                                    members={members}
                                    onDone={() => setEditing(null)}
                                />
                            </Card>
                        ) : (
                            <Card
                                key={rule.id}
                                title={
                                    <span className="inline-flex items-center gap-2">
                                        {rule.name}
                                        <Badge tone={rule.enabled ? 'green' : 'gray'}>
                                            {rule.enabled ? 'Enabled' : 'Disabled'}
                                        </Badge>
                                    </span>
                                }
                                actions={
                                    <span className="flex gap-1">
                                        <Button variant="ghost" size="sm" onClick={() => toggle(rule)}>
                                            {rule.enabled ? 'Disable' : 'Enable'}
                                        </Button>
                                        <Button variant="ghost" size="sm" onClick={() => setEditing(rule.id)}>
                                            Edit
                                        </Button>
                                        <Button variant="danger" size="sm" onClick={() => destroy(rule)}>
                                            Delete
                                        </Button>
                                    </span>
                                }
                            >
                                <RuleSummary
                                    rule={rule}
                                    project={projects.find((project) => project.id === rule.project_id)}
                                    members={members}
                                />
                            </Card>
                        ),
                    )}
                </div>
                <Card title="New rule">
                    {projects.length === 0 ? (
                        <EmptyState>Create a project before adding rules.</EmptyState>
                    ) : (
                        <RuleForm rule={null} organization={organization} projects={projects} members={members} />
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}

function RuleSummary({ rule, project, members }: { rule: AutomationRule; project?: RuleProject; members: UserRef[] }) {
    const describe = (kind: ValueKind, value: RuleValue): string => {
        if (value === null || value === '') return kind === 'assignee' ? 'nobody' : '—';
        switch (kind) {
            case 'label':
                return project?.labels.find((label) => label.id === value)?.name ?? `#${value}`;
            case 'column':
                return project?.columns.find((column) => column.id === value)?.name ?? `#${value}`;
            case 'assignee':
                return members.find((member) => member.id === value)?.name ?? `#${value}`;
            default:
                return String(value);
        }
    };

    return (
        <dl className="grid grid-cols-4 gap-2 text-sm">
            <dt className="text-xs text-zinc-500">Project</dt>
            <dd className="col-span-3">{rule.project.name}</dd>
            <dt className="text-xs text-zinc-500">When</dt>
            <dd className="col-span-3">{humanize(rule.trigger)}</dd>
            <dt className="text-xs text-zinc-500">If</dt>
            <dd className="col-span-3">
                {rule.conditions.length === 0
                    ? 'Always'
                    : rule.conditions
                          .map((condition) =>
                              condition.operator === 'is_set' || condition.operator === 'is_not_set'
                                  ? `${condition.field} ${humanize(condition.operator).toLowerCase()}`
                                  : `${condition.field} ${condition.operator === 'is' ? 'is' : 'is not'} ${describe(condition.field, condition.value)}`,
                          )
                          .join(' and ')}
            </dd>
            <dt className="text-xs text-zinc-500">Then</dt>
            <dd className="col-span-3">
                <ol className="list-inside list-decimal">
                    {rule.actions.map((action, index) => (
                        <li key={index}>
                            {humanize(action.type)}: {describe(actionKinds[action.type], action.value)}
                        </li>
                    ))}
                </ol>
            </dd>
        </dl>
    );
}

interface RuleFormProps {
    rule: AutomationRule | null;
    organization: OrganizationRef;
    projects: RuleProject[];
    members: UserRef[];
    onDone?: () => void;
}

function RuleForm({ rule, organization, projects, members, onDone }: RuleFormProps) {
    const form = useForm<RuleData>(ruleData(rule, projects));
    const project = projects.find((candidate) => candidate.id === form.data.project_id);
    const errorFor = (key: string) => (form.errors as Record<string, string | undefined>)[key];

    const submit = (event: FormEvent) => {
        event.preventDefault();
        const onSuccess = () => {
            if (rule) onDone?.();
            else form.reset();
        };
        if (rule) form.put(`/automation-rules/${rule.id}`, { preserveScroll: true, onSuccess });
        else form.post(`/organizations/${organization.id}/automation-rules`, { preserveScroll: true, onSuccess });
    };

    const setCondition = (index: number, condition: RuleCondition) =>
        form.setData(
            'conditions',
            form.data.conditions.map((current, position) => (position === index ? condition : current)),
        );

    const setAction = (index: number, action: RuleAction) =>
        form.setData(
            'actions',
            form.data.actions.map((current, position) => (position === index ? action : current)),
        );

    return (
        <form onSubmit={submit} className="flex flex-col gap-4">
            <div className="grid gap-3 sm:grid-cols-2">
                <Field label="Name" htmlFor={`rule-name-${rule?.id ?? 'new'}`} error={form.errors.name}>
                    <TextInput
                        id={`rule-name-${rule?.id ?? 'new'}`}
                        required
                        maxLength={100}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </Field>
                <Field label="Project" htmlFor={`rule-project-${rule?.id ?? 'new'}`} error={form.errors.project_id}>
                    <Select
                        id={`rule-project-${rule?.id ?? 'new'}`}
                        value={form.data.project_id ?? ''}
                        onChange={(event) => form.setData('project_id', numberOrNull(event.target.value))}
                    >
                        {projects.map((candidate) => (
                            <option key={candidate.id} value={candidate.id}>
                                {candidate.name}
                            </option>
                        ))}
                    </Select>
                </Field>
                <Field label="When" htmlFor={`rule-trigger-${rule?.id ?? 'new'}`} error={form.errors.trigger}>
                    <Select
                        id={`rule-trigger-${rule?.id ?? 'new'}`}
                        value={form.data.trigger}
                        onChange={(event) => form.setData('trigger', event.target.value as AutomationTrigger)}
                    >
                        {automationTriggers.map((trigger) => (
                            <option key={trigger} value={trigger}>
                                {humanize(trigger)}
                            </option>
                        ))}
                    </Select>
                </Field>
                <div className="flex items-end pb-2">
                    <Checkbox
                        label="Enabled"
                        checked={form.data.enabled}
                        onChange={(event) => form.setData('enabled', event.target.checked)}
                    />
                </div>
            </div>

            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 text-xs font-medium text-zinc-700">Conditions (all must match)</legend>
                {form.data.conditions.map((condition, index) => (
                    <div key={index}>
                        <div className="flex flex-wrap items-center gap-2">
                            <Select
                                aria-label="Field"
                                className="w-32"
                                value={condition.field}
                                onChange={(event) => {
                                    const field = event.target.value as ConditionField;
                                    setCondition(index, { ...condition, field, value: defaultValue(field) });
                                }}
                            >
                                {conditionFields.map((field) => (
                                    <option key={field} value={field}>
                                        {humanize(field)}
                                    </option>
                                ))}
                            </Select>
                            <Select
                                aria-label="Operator"
                                className="w-32"
                                value={condition.operator}
                                onChange={(event) => {
                                    const operator = event.target.value as ConditionOperator;
                                    const valueless = operator === 'is_set' || operator === 'is_not_set';
                                    setCondition(index, {
                                        ...condition,
                                        operator,
                                        value: valueless ? null : (condition.value ?? defaultValue(condition.field)),
                                    });
                                }}
                            >
                                {conditionOperators.map((operator) => (
                                    <option key={operator} value={operator}>
                                        {humanize(operator).toLowerCase()}
                                    </option>
                                ))}
                            </Select>
                            {condition.operator !== 'is_set' && condition.operator !== 'is_not_set' && (
                                <ValueInput
                                    kind={condition.field}
                                    value={condition.value}
                                    project={project}
                                    members={members}
                                    onChange={(value) => setCondition(index, { ...condition, value })}
                                />
                            )}
                            <Button
                                variant="ghost"
                                size="sm"
                                onClick={() =>
                                    form.setData(
                                        'conditions',
                                        form.data.conditions.filter((_, position) => position !== index),
                                    )
                                }
                            >
                                Remove
                            </Button>
                        </div>
                        <InputError message={errorFor(`conditions.${index}.field`)} />
                        <InputError message={errorFor(`conditions.${index}.operator`)} />
                        <InputError message={errorFor(`conditions.${index}.value`)} />
                    </div>
                ))}
                <InputError message={errorFor('conditions')} />
                <div>
                    <Button
                        variant="secondary"
                        size="sm"
                        onClick={() =>
                            form.setData('conditions', [
                                ...form.data.conditions,
                                { field: 'priority', operator: 'is', value: 'urgent' },
                            ])
                        }
                    >
                        Add condition
                    </Button>
                </div>
            </fieldset>

            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 text-xs font-medium text-zinc-700">Actions (run in order)</legend>
                {form.data.actions.map((action, index) => (
                    <div key={index}>
                        <div className="flex flex-wrap items-start gap-2">
                            <Select
                                aria-label="Action"
                                className="w-44"
                                value={action.type}
                                onChange={(event) => {
                                    const type = event.target.value as ActionType;
                                    setAction(index, { type, value: defaultValue(actionKinds[type]) });
                                }}
                            >
                                {actionTypes.map((type) => (
                                    <option key={type} value={type}>
                                        {humanize(type)}
                                    </option>
                                ))}
                            </Select>
                            <ValueInput
                                kind={actionKinds[action.type]}
                                value={action.value}
                                project={project}
                                members={members}
                                onChange={(value) => setAction(index, { ...action, value })}
                            />
                            <Button
                                variant="ghost"
                                size="sm"
                                disabled={form.data.actions.length === 1}
                                onClick={() =>
                                    form.setData(
                                        'actions',
                                        form.data.actions.filter((_, position) => position !== index),
                                    )
                                }
                            >
                                Remove
                            </Button>
                        </div>
                        <InputError message={errorFor(`actions.${index}.type`)} />
                        <InputError message={errorFor(`actions.${index}.value`)} />
                    </div>
                ))}
                <InputError message={errorFor('actions')} />
                <div>
                    <Button
                        variant="secondary"
                        size="sm"
                        onClick={() =>
                            form.setData('actions', [...form.data.actions, { type: 'set_priority', value: 'high' }])
                        }
                    >
                        Add action
                    </Button>
                </div>
            </fieldset>

            <div className="flex gap-2">
                <Button type="submit" disabled={form.processing}>
                    {rule ? 'Save rule' : 'Create rule'}
                </Button>
                {onDone && (
                    <Button variant="ghost" onClick={onDone}>
                        Cancel
                    </Button>
                )}
            </div>
        </form>
    );
}

interface ValueInputProps {
    kind: ValueKind;
    value: RuleValue;
    project?: RuleProject;
    members: UserRef[];
    onChange: (value: RuleValue) => void;
}

function ValueInput({ kind, value, project, members, onChange }: ValueInputProps) {
    const select = (options: ReactNode, placeholder: string) => (
        <Select
            aria-label="Value"
            className="w-44"
            value={value ?? ''}
            onChange={(event) => onChange(numberOrNull(event.target.value))}
        >
            <option value="">{placeholder}</option>
            {options}
        </Select>
    );

    switch (kind) {
        case 'priority':
            return (
                <Select
                    aria-label="Value"
                    className="w-44"
                    value={value ?? 'none'}
                    onChange={(event) => onChange(event.target.value)}
                >
                    {priorities.map((priority) => (
                        <option key={priority} value={priority}>
                            {humanize(priority)}
                        </option>
                    ))}
                </Select>
            );
        case 'label':
            return select(
                project?.labels.map((label) => (
                    <option key={label.id} value={label.id}>
                        {label.name}
                    </option>
                )),
                'Choose a label',
            );
        case 'column':
            return select(
                project?.columns.map((column) => (
                    <option key={column.id} value={column.id}>
                        {column.name}
                    </option>
                )),
                'Choose a column',
            );
        case 'assignee':
            return select(
                members.map((member) => (
                    <option key={member.id} value={member.id}>
                        {member.name}
                    </option>
                )),
                'Nobody',
            );
        case 'comment':
            return (
                <TextArea
                    aria-label="Comment"
                    rows={2}
                    maxLength={1000}
                    className="min-w-56 flex-1"
                    value={typeof value === 'string' ? value : ''}
                    onChange={(event) => onChange(event.target.value)}
                />
            );
    }
}
