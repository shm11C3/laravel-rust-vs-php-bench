export type Role = 'owner' | 'admin' | 'member' | 'guest';
export type Plan = 'free' | 'team' | 'business';
export type Visibility = 'organization' | 'private';
export type Priority = 'none' | 'low' | 'medium' | 'high' | 'urgent';
export type Recurrence = 'none' | 'daily' | 'weekly' | 'monthly';
export type TaskStatus = 'open' | 'done' | 'all';
export type DueFilter = 'overdue' | 'today' | 'week' | 'none';

export const roles: Role[] = ['owner', 'admin', 'member', 'guest'];
export const plans: Plan[] = ['free', 'team', 'business'];
export const priorities: Priority[] = ['none', 'low', 'medium', 'high', 'urgent'];
export const recurrences: Recurrence[] = ['none', 'daily', 'weekly', 'monthly'];

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    timezone: string;
    /** Null until the address is confirmed; absent from backends that predate verification. */
    email_verified_at?: string | null;
}

export interface SharedProps {
    [key: string]: unknown;
    auth: { user: AuthUser | null };
    flash?: { success?: string | null; token?: string | null } | null;
    unread_notifications: number;
}

export interface UserRef {
    id: number;
    name: string;
}

export interface UserWithEmail extends UserRef {
    email: string;
}

export interface LabelRef {
    id: number;
    name: string;
    color: string;
}

export interface TaskRef {
    id: number;
    key: string;
    title: string;
}

export interface Organization {
    id: number;
    name: string;
    slug: string;
    plan: Plan;
    created_at: string;
    updated_at: string;
}

export interface OrganizationRef {
    id: number;
    name: string;
}

export interface Project {
    id: number;
    organization_id: number;
    key: string;
    name: string;
    description: string | null;
    visibility: Visibility;
    lead_id: number | null;
    next_task_number: number;
    archived_at: string | null;
    created_at: string;
    updated_at: string;
}

/** The minimum every project-scoped page receives, so shared navigation can rely on it. */
export interface ProjectRef {
    id: number;
    key: string;
    name: string;
    organization_id: number;
    archived_at: string | null;
}

export interface ColumnRef {
    id: number;
    name: string;
    position?: number;
    wip_limit?: number | null;
    is_done?: boolean;
}

export interface TaskSummary {
    id: number;
    number: number;
    key: string;
    title: string;
    priority: Priority;
    column_id: number;
    assignee: UserRef | null;
    due_on: string | null;
    position: number;
    completed_at: string | null;
    parent_id: number | null;
    labels: LabelRef[];
    subtasks_count: number;
    comments_count: number;
    milestone_id: number | null;
}

export interface TaskDetail extends TaskSummary {
    description: string | null;
    estimate_minutes: number | null;
    recurrence: Recurrence;
    /** Null once the reporting user deleted their account. */
    reporter: UserRef | null;
    parent: TaskRef | null;
    column: { id: number; name: string };
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
    page?: number | null;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from?: number | null;
    to?: number | null;
    links: PaginationLink[];
}

export interface Activity {
    id: number;
    kind: string;
    properties: Record<string, unknown> | null;
    created_at: string;
    user: UserRef | null;
    task?: TaskRef | null;
}

export interface NotificationData {
    task_key?: string;
    task_title?: string;
    actor_name?: string;
    excerpt?: string | null;
}

export interface UserNotification {
    id: number;
    kind: string;
    data: NotificationData | null;
    read_at: string | null;
    created_at: string;
    task: TaskRef | null;
}

export type TaskFilterKey = 'assignee' | 'label' | 'priority' | 'due' | 'q' | 'status';
export const taskFilterKeys: TaskFilterKey[] = ['assignee', 'label', 'priority', 'due', 'q', 'status'];
/** A custom field filter key; the task list query spells it `cf[ID]`. */
export type CustomFieldFilterKey = `cf.${number}`;
export type TaskFilters = Partial<Record<TaskFilterKey, string | number | null>> & {
    [key: CustomFieldFilterKey]: string | number | null | undefined;
};

export interface SavedFilter {
    id: number;
    user_id: number;
    project_id: number;
    name: string;
    filters: TaskFilters;
    created_at: string;
}

export interface ChecklistItem {
    id: number;
    task_id: number;
    body: string;
    is_done: boolean;
    position: number;
}

export interface Comment {
    id: number;
    body: string;
    user: UserRef;
    edited_at: string | null;
    created_at: string;
    can_edit: boolean;
}

export interface Attachment {
    id: number;
    filename: string;
    mime: string;
    size: number;
    user: UserRef;
    created_at: string;
    can_delete: boolean;
}

export type AutomationTrigger = 'task_created' | 'task_moved' | 'task_completed' | 'due_soon';
export type ConditionField = 'priority' | 'label' | 'column' | 'assignee';
export type ConditionOperator = 'is' | 'is_not' | 'is_set' | 'is_not_set';
export type ActionType = 'set_assignee' | 'add_label' | 'set_priority' | 'move_to_column' | 'post_comment';
export type RuleValue = string | number | null;

export const automationTriggers: AutomationTrigger[] = ['task_created', 'task_moved', 'task_completed', 'due_soon'];
export const conditionFields: ConditionField[] = ['priority', 'label', 'column', 'assignee'];
export const conditionOperators: ConditionOperator[] = ['is', 'is_not', 'is_set', 'is_not_set'];
export const actionTypes: ActionType[] = [
    'set_assignee',
    'add_label',
    'set_priority',
    'move_to_column',
    'post_comment',
];

export type RuleCondition = {
    field: ConditionField;
    operator: ConditionOperator;
    value: RuleValue;
};

export type RuleAction = {
    type: ActionType;
    value: RuleValue;
};

export interface AutomationRule {
    id: number;
    organization_id: number;
    project_id: number;
    name: string;
    trigger: AutomationTrigger;
    conditions: RuleCondition[];
    actions: RuleAction[];
    enabled: boolean;
    created_at: string;
    updated_at: string;
    project: { id: number; name: string };
}

export const webhookEvents = [
    'task.created',
    'task.updated',
    'task.moved',
    'task.assigned',
    'task.completed',
    'comment.posted',
    'attachment.uploaded',
    'member.joined',
] as const;
export type WebhookEvent = (typeof webhookEvents)[number];

export interface WebhookDelivery {
    id: number;
    webhook_id: number;
    event: string;
    payload: unknown;
    status_code: number | null;
    attempted_at: string;
    succeeded: boolean;
}

export interface Webhook {
    id: number;
    organization_id: number;
    url: string;
    events: string[];
    enabled: boolean;
    last_delivered_at: string | null;
    created_at: string;
    updated_at: string;
    recent_deliveries: WebhookDelivery[];
}

export interface DurationTotal {
    minutes: number;
    formatted: string;
}

export interface MilestoneRef {
    id: number;
    name: string;
}

export interface MilestoneProgress {
    total: number;
    done: number;
    percent: number;
}

export interface Milestone {
    id: number;
    project_id: number;
    name: string;
    description: string | null;
    starts_on: string | null;
    due_on: string | null;
    closed_at: string | null;
    created_at: string;
    updated_at: string;
    progress: MilestoneProgress;
}

export interface BurndownPoint {
    date: string;
    remaining: number;
}

/** One edge of the dependency graph as Tasks/Show sends it; `id` is the dependency row, not the task. */
export interface TaskDependency {
    id: number;
    task: TaskRef & { completed_at: string | null };
}

export const tokenAbilities = ['read', 'write'] as const;
export type TokenAbility = (typeof tokenAbilities)[number];

export interface ApiToken {
    id: number;
    name: string;
    abilities: string[];
    last_used_at: string | null;
    expires_at: string | null;
    created_at: string;
}

export interface TaskTemplate {
    id: number;
    project_id: number;
    name: string;
    title: string;
    description: string | null;
    priority: Priority;
    estimate_minutes: number | null;
    label_ids: number[];
    checklist: string[];
    created_at: string;
    updated_at: string;
}

/** Plan usage on Organizations/Show; a null limit means unlimited. */
export interface PlanUsage {
    projects: number;
    projects_limit: number | null;
    members: number;
    members_limit: number | null;
}

export interface ProjectSummaryRef {
    id: number;
    key: string;
    name: string;
}

export interface SearchComment {
    id: number;
    excerpt: string;
    task: TaskRef;
    user: UserRef;
    created_at: string;
}

export interface UserProfile {
    id: number;
    name: string;
    email: string;
    timezone: string;
    email_verified_at: string | null;
}

export const customFieldKinds = ['text', 'number', 'date', 'select'] as const;
export type CustomFieldKind = (typeof customFieldKinds)[number];

/** What a task list needs to render a custom field filter. */
export interface CustomFieldRef {
    id: number;
    name: string;
    kind: CustomFieldKind;
    options: string[] | null;
}

export interface CustomField extends CustomFieldRef {
    project_id: number;
    required: boolean;
    position: number;
    created_at: string;
    updated_at: string;
}

/** A field with this task's value, as Tasks/Show sends it. Values are stored as strings. */
export interface TaskCustomField extends CustomFieldRef {
    required: boolean;
    value: string | number | null;
}

export interface AuditLog {
    id: number;
    action: string;
    subject_type: string;
    subject_id: number | null;
    changes: Record<string, unknown> | null;
    ip_address: string | null;
    created_at: string;
    user: UserRef | null;
}

export interface WorkloadRow {
    user: UserRef;
    open_tasks: number;
    overdue_tasks: number;
    estimate_minutes: number;
    estimate_formatted: string;
    projects: (ProjectSummaryRef & { open_tasks: number })[];
}

/** Cycle time statistics in hours; null when no task was completed. */
export interface CycleTimeStats {
    completed: number;
    average_hours: number | null;
    median_hours: number | null;
    p90_hours: number | null;
}
