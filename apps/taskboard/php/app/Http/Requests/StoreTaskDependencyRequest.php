<?php

namespace App\Http\Requests;

use App\Models\Task;
use App\Models\TaskDependency;
use App\Support\DependencyGraph;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Validator;

class StoreTaskDependencyRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->task());
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'blocked_by_id' => [
                'bail',
                'required',
                'integer',
                Rule::exists('tasks', 'id')->where('project_id', $this->task()->project_id),
                Rule::notIn([$this->task()->id]),
                Rule::unique(TaskDependency::class)->where('task_id', $this->task()->id),
            ],
        ];
    }

    /**
     * @return array<string, string>
     */
    public function messages(): array
    {
        return [
            'blocked_by_id.not_in' => 'A task cannot be blocked by itself.',
            'blocked_by_id.unique' => 'This task is already blocked by that task.',
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($validator->errors()->has('blocked_by_id')) {
                    return;
                }

                $edges = TaskDependency::query()
                    ->whereIn('task_id', Task::query()->select('id')->where('project_id', $this->task()->project_id))
                    ->get(['task_id', 'blocked_by_id'])
                    ->map(fn (TaskDependency $dependency) => [$dependency->task_id, $dependency->blocked_by_id]);

                if (DependencyGraph::wouldCreateCycle($edges, $this->task()->id, $this->blockedById())) {
                    $validator->errors()->add('blocked_by_id', 'That task already waits on this one, so this would create a cycle.');
                }
            },
        ];
    }

    public function blockedById(): int
    {
        return (int) $this->input('blocked_by_id');
    }

    public function task(): Task
    {
        return $this->route('task');
    }
}
