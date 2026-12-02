<?php

namespace App\Http\Requests;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Models\Project;
use App\Models\Task;
use App\Rules\AssignableUser;
use App\Rules\ProjectLabels;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

class StoreTaskRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Task::class, $this->project()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            ...static::detailRules(),
            'column_id' => ['nullable', 'integer', Rule::exists('columns', 'id')->where('project_id', $this->project()->id)],
            'assignee_id' => ['nullable', 'bail', 'integer', new AssignableUser($this->project())],
            'label_ids' => ['nullable', 'array', new ProjectLabels($this->project())],
            'milestone_id' => static::milestoneRules($this->project()),
        ];
    }

    /**
     * Any milestone of the project, closed ones included.
     *
     * @return array<mixed>
     */
    public static function milestoneRules(Project $project): array
    {
        return ['nullable', 'integer', Rule::exists('milestones', 'id')->where('project_id', $project->id)];
    }

    /**
     * The fields shared with UpdateTaskRequest.
     *
     * @return array<string, array<mixed>>
     */
    public static function detailRules(): array
    {
        return [
            'title' => ['required', 'string', 'max:200'],
            'description' => ['nullable', 'string', 'max:20000'],
            'priority' => ['nullable', Rule::enum(Priority::class)],
            'due_on' => ['nullable', 'date'],
            'estimate_minutes' => ['nullable', 'integer', 'between:1,100000'],
            'recurrence' => ['nullable', Rule::enum(Recurrence::class)],
        ];
    }

    /**
     * @return array<string, mixed>
     */
    public function taskAttributes(): array
    {
        return $this->safe()->except('label_ids');
    }

    /**
     * @return list<int>
     */
    public function labelIds(): array
    {
        return array_map(intval(...), $this->validated('label_ids') ?? []);
    }

    public function project(): Project
    {
        return $this->route('project');
    }
}
