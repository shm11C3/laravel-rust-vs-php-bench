import { humanize } from '../lib/format';
import {
    priorities,
    type CustomFieldFilterKey,
    type CustomFieldRef,
    type LabelRef,
    type TaskFilterKey,
    type TaskFilters,
    type UserRef,
} from '../types';
import { Field, Select, TextInput } from './form';

interface Props {
    value: TaskFilters;
    onChange: (value: TaskFilters) => void;
    members: UserRef[];
    labels: LabelRef[];
    customFields?: CustomFieldRef[];
}

/** The task list query fields, shared by the task list and the saved filter form. */
export default function TaskFilterFields({ value, onChange, members, labels, customFields = [] }: Props) {
    const text = (key: TaskFilterKey | CustomFieldFilterKey) =>
        value[key] === null || value[key] === undefined ? '' : String(value[key]);
    const set = (key: TaskFilterKey | CustomFieldFilterKey, next: string) => onChange({ ...value, [key]: next });

    return (
        <>
            <Field label="Search" htmlFor="filter-q" className="min-w-48 flex-1">
                <TextInput
                    id="filter-q"
                    type="search"
                    placeholder="Title or description"
                    value={text('q')}
                    onChange={(event) => set('q', event.target.value)}
                />
            </Field>
            <Field label="Status" htmlFor="filter-status">
                <Select
                    id="filter-status"
                    value={text('status') || 'open'}
                    onChange={(event) => set('status', event.target.value)}
                >
                    <option value="open">Open</option>
                    <option value="done">Done</option>
                    <option value="all">All</option>
                </Select>
            </Field>
            <Field label="Assignee" htmlFor="filter-assignee">
                <Select
                    id="filter-assignee"
                    value={text('assignee')}
                    onChange={(event) => set('assignee', event.target.value)}
                >
                    <option value="">Anyone</option>
                    <option value="me">Me</option>
                    <option value="none">Unassigned</option>
                    {members.map((member) => (
                        <option key={member.id} value={member.id}>
                            {member.name}
                        </option>
                    ))}
                </Select>
            </Field>
            <Field label="Label" htmlFor="filter-label">
                <Select id="filter-label" value={text('label')} onChange={(event) => set('label', event.target.value)}>
                    <option value="">Any label</option>
                    {labels.map((label) => (
                        <option key={label.id} value={label.id}>
                            {label.name}
                        </option>
                    ))}
                </Select>
            </Field>
            <Field label="Priority" htmlFor="filter-priority">
                <Select
                    id="filter-priority"
                    value={text('priority')}
                    onChange={(event) => set('priority', event.target.value)}
                >
                    <option value="">Any priority</option>
                    {priorities.map((priority) => (
                        <option key={priority} value={priority}>
                            {humanize(priority)}
                        </option>
                    ))}
                </Select>
            </Field>
            <Field label="Due" htmlFor="filter-due">
                <Select id="filter-due" value={text('due')} onChange={(event) => set('due', event.target.value)}>
                    <option value="">Any time</option>
                    <option value="overdue">Overdue</option>
                    <option value="today">Today</option>
                    <option value="week">This week</option>
                    <option value="none">No due date</option>
                </Select>
            </Field>
            {customFields.map((field) => {
                const key: CustomFieldFilterKey = `cf.${field.id}`;
                const id = `filter-cf-${field.id}`;
                return (
                    <Field key={field.id} label={field.name} htmlFor={id}>
                        {field.kind === 'select' ? (
                            <Select id={id} value={text(key)} onChange={(event) => set(key, event.target.value)}>
                                <option value="">Any</option>
                                {(field.options ?? []).map((option) => (
                                    <option key={option} value={option}>
                                        {option}
                                    </option>
                                ))}
                            </Select>
                        ) : (
                            <TextInput
                                id={id}
                                type={field.kind === 'text' ? 'text' : field.kind}
                                step={field.kind === 'number' ? 'any' : undefined}
                                placeholder={field.kind === 'text' ? 'Exact value' : undefined}
                                value={text(key)}
                                onChange={(event) => set(key, event.target.value)}
                            />
                        )}
                    </Field>
                );
            })}
        </>
    );
}
