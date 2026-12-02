<?php

namespace App\Http\Requests;

use App\Enums\Priority;
use App\Models\Project;
use App\Models\TaskTemplate;
use App\Rules\ProjectLabels;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Unique;

class StoreTaskTemplateRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [TaskTemplate::class, $this->project()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:50', $this->uniqueName()],
            'title' => ['required', 'string', 'max:200'],
            'description' => ['nullable', 'string', 'max:20000'],
            'priority' => ['nullable', Rule::enum(Priority::class)],
            'estimate_minutes' => ['nullable', 'integer', 'between:1,100000'],
            'label_ids' => ['nullable', 'array', new ProjectLabels($this->project())],
            'checklist' => ['nullable', 'array', 'max:50'],
            'checklist.*' => ['required', 'string', 'max:500'],
        ];
    }

    /**
     * Missing lists are stored empty and label ids as integers.
     *
     * @return array<string, mixed>
     */
    public function templateAttributes(): array
    {
        return [
            ...$this->validated(),
            'priority' => $this->validated('priority') ?? Priority::None,
            'label_ids' => array_values(array_unique(array_map(intval(...), $this->validated('label_ids') ?? []))),
            'checklist' => array_values($this->validated('checklist') ?? []),
        ];
    }

    protected function uniqueName(): Unique
    {
        return Rule::unique(TaskTemplate::class, 'name')->where('project_id', $this->project()->id);
    }

    protected function project(): Project
    {
        return $this->route('project');
    }
}
