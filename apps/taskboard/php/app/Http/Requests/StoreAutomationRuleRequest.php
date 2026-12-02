<?php

namespace App\Http\Requests;

use App\Enums\AutomationAction;
use App\Enums\AutomationTrigger;
use App\Enums\ConditionField;
use App\Enums\ConditionOperator;
use App\Enums\Priority;
use App\Models\AutomationRule;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Exists;

/**
 * A rule's conditions and actions are validated item by item: what a value must be depends on
 * the condition's field (or the action's type), and labels and columns must belong to the
 * rule's project.
 */
class StoreAutomationRuleRequest extends FormRequest
{
    private Project|false|null $project = false;

    public function authorize(): Response
    {
        return Gate::inspect('create', [AutomationRule::class, $this->organization()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'project_id' => ['required', 'integer', Rule::exists(Project::class, 'id')->where('organization_id', $this->organization()->id)],
            'name' => ['required', 'string', 'max:100'],
            'trigger' => ['required', Rule::enum(AutomationTrigger::class)],
            'enabled' => ['boolean'],
            'conditions' => ['present', 'list'],
            'conditions.*' => ['array'],
            'conditions.*.field' => ['required', Rule::enum(ConditionField::class)],
            'conditions.*.operator' => ['required', Rule::enum(ConditionOperator::class)],
            'actions' => ['required', 'list'],
            'actions.*' => ['array'],
            'actions.*.type' => ['required', Rule::enum(AutomationAction::class)],
            ...$this->valueRules(),
        ];
    }

    /**
     * The validated rule, with values cast to what they refer to and no value for
     * is_set / is_not_set conditions.
     *
     * @return array<string, mixed>
     */
    public function rule(): array
    {
        return [
            ...$this->safe()->only(['project_id', 'name', 'trigger', 'enabled']),
            'conditions' => array_map(fn (array $condition) => [
                'field' => $condition['field'],
                'operator' => $condition['operator'],
                'value' => self::cast($condition['value'] ?? null, ConditionField::from($condition['field']) !== ConditionField::Priority),
            ], $this->validated('conditions')),
            'actions' => array_map(fn (array $action) => [
                'type' => $action['type'],
                'value' => self::cast($action['value'] ?? null, in_array(AutomationAction::from($action['type']), [
                    AutomationAction::SetAssignee, AutomationAction::AddLabel, AutomationAction::MoveToColumn,
                ], true)),
            ], $this->validated('actions')),
        ];
    }

    protected function organization(): Organization
    {
        return $this->route('organization');
    }

    /**
     * @return array<string, list<mixed>>
     */
    private function valueRules(): array
    {
        $rules = [];

        foreach ($this->items('conditions') as $index => $condition) {
            $field = ConditionField::tryFrom((string) ($condition['field'] ?? ''));
            $operator = ConditionOperator::tryFrom((string) ($condition['operator'] ?? ''));

            if ($field !== null && $operator?->takesValue()) {
                $rules["conditions.{$index}.value"] = match ($field) {
                    ConditionField::Priority => ['required', Rule::enum(Priority::class)],
                    ConditionField::Label => ['required', 'integer', ...$this->inProject('labels')],
                    ConditionField::Column => ['required', 'integer', ...$this->inProject('columns')],
                    ConditionField::Assignee => ['nullable', 'integer', $this->organizationMember()],
                };
            }
        }

        foreach ($this->items('actions') as $index => $action) {
            $type = AutomationAction::tryFrom((string) ($action['type'] ?? ''));

            if ($type !== null) {
                $rules["actions.{$index}.value"] = match ($type) {
                    AutomationAction::SetAssignee => ['nullable', 'integer', $this->organizationMember()],
                    AutomationAction::AddLabel => ['required', 'integer', ...$this->inProject('labels')],
                    AutomationAction::SetPriority => ['required', Rule::enum(Priority::class)],
                    AutomationAction::MoveToColumn => ['required', 'integer', ...$this->inProject('columns')],
                    AutomationAction::PostComment => ['required', 'string', 'max:1000'],
                };
            }
        }

        return $rules;
    }

    /**
     * @return array<int, array<mixed>>
     */
    private function items(string $key): array
    {
        $items = $this->input($key);

        return is_array($items) ? array_filter($items, is_array(...)) : [];
    }

    /**
     * Checked only once the project is known to be valid, so a bad project_id doesn't also
     * flag every label and column.
     *
     * @return list<mixed>
     */
    private function inProject(string $table): array
    {
        $project = $this->selectedProject();

        return $project === null ? [] : [Rule::exists($table, 'id')->where('project_id', $project->id)];
    }

    private function organizationMember(): Exists
    {
        return Rule::exists(Membership::class, 'user_id')->where('organization_id', $this->organization()->id);
    }

    private function selectedProject(): ?Project
    {
        if ($this->project === false) {
            $id = $this->input('project_id');

            $this->project = filter_var($id, FILTER_VALIDATE_INT) === false
                ? null
                : $this->organization()->projects()->find($id);
        }

        return $this->project;
    }

    private static function cast(mixed $value, bool $isId): int|string|null
    {
        return match (true) {
            $value === null => null,
            $isId => (int) $value,
            default => (string) $value,
        };
    }
}
