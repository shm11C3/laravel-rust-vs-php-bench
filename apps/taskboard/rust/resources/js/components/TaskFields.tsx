import { humanize } from '../lib/format';
import { priorities, recurrences, type MilestoneRef, type Priority, type Recurrence } from '../types';
import { Field, numberOrNull, Select, TextArea, TextInput } from './form';

export interface TaskFieldValues {
    title: string;
    description: string | null;
    priority: Priority;
    due_on: string | null;
    estimate_minutes: number | null;
    recurrence: Recurrence;
}

interface Props {
    data: TaskFieldValues;
    errors: Partial<Record<string, string>>;
    onChange: <K extends keyof TaskFieldValues>(key: K, value: TaskFieldValues[K]) => void;
}

/** The task fields that both creating and editing a task accept. */
export default function TaskFields({ data, errors, onChange }: Props) {
    return (
        <>
            <Field label="Title" htmlFor="title" error={errors.title} className="sm:col-span-2">
                <TextInput
                    id="title"
                    required
                    maxLength={200}
                    autoFocus
                    value={data.title}
                    onChange={(event) => onChange('title', event.target.value)}
                />
            </Field>
            <Field label="Description" htmlFor="description" error={errors.description} className="sm:col-span-2">
                <TextArea
                    id="description"
                    rows={6}
                    maxLength={20000}
                    value={data.description ?? ''}
                    onChange={(event) => onChange('description', event.target.value || null)}
                />
            </Field>
            <Field label="Priority" htmlFor="priority" error={errors.priority}>
                <Select
                    id="priority"
                    value={data.priority}
                    onChange={(event) => onChange('priority', event.target.value as Priority)}
                >
                    {priorities.map((priority) => (
                        <option key={priority} value={priority}>
                            {humanize(priority)}
                        </option>
                    ))}
                </Select>
            </Field>
            <Field label="Due date" htmlFor="due_on" error={errors.due_on}>
                <TextInput
                    id="due_on"
                    type="date"
                    value={data.due_on ?? ''}
                    onChange={(event) => onChange('due_on', event.target.value || null)}
                />
            </Field>
            <Field label="Estimate (minutes)" htmlFor="estimate_minutes" error={errors.estimate_minutes}>
                <TextInput
                    id="estimate_minutes"
                    type="number"
                    min={1}
                    max={100000}
                    value={data.estimate_minutes ?? ''}
                    onChange={(event) => onChange('estimate_minutes', numberOrNull(event.target.value))}
                />
            </Field>
            <Field label="Repeats" htmlFor="recurrence" error={errors.recurrence}>
                <Select
                    id="recurrence"
                    value={data.recurrence}
                    onChange={(event) => onChange('recurrence', event.target.value as Recurrence)}
                >
                    {recurrences.map((recurrence) => (
                        <option key={recurrence} value={recurrence}>
                            {recurrence === 'none' ? 'Does not repeat' : humanize(recurrence)}
                        </option>
                    ))}
                </Select>
            </Field>
        </>
    );
}

interface MilestoneSelectProps {
    id?: string;
    value: number | null;
    milestones: MilestoneRef[];
    onChange: (value: number | null) => void;
}

/** Only open milestones are offered, so a task already on a closed one keeps it as an extra option. */
export function MilestoneSelect({ id, value, milestones, onChange }: MilestoneSelectProps) {
    const missing = value !== null && !milestones.some((milestone) => milestone.id === value);
    return (
        <Select
            id={id}
            aria-label={id ? undefined : 'Milestone'}
            value={value ?? ''}
            onChange={(event) => onChange(numberOrNull(event.target.value))}
        >
            <option value="">No milestone</option>
            {missing && <option value={value}>Closed milestone #{value}</option>}
            {milestones.map((milestone) => (
                <option key={milestone.id} value={milestone.id}>
                    {milestone.name}
                </option>
            ))}
        </Select>
    );
}
