<?php

namespace App\Http\Requests;

use App\Models\Milestone;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Unique;
use Illuminate\Validation\Validator;

class StoreMilestoneRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Milestone::class, $this->project()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:100', $this->uniqueName()],
            'description' => ['nullable', 'string', 'max:2000'],
            'starts_on' => ['nullable', 'date'],
            'due_on' => ['nullable', 'date'],
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($validator->errors()->hasAny(['starts_on', 'due_on']) || ! $this->filled(['starts_on', 'due_on'])) {
                    return;
                }

                if (Carbon::parse($this->input('due_on'))->lt(Carbon::parse($this->input('starts_on')))) {
                    $validator->errors()->add('due_on', 'The due date must not be before the start date.');
                }
            },
        ];
    }

    protected function uniqueName(): Unique
    {
        return Rule::unique(Milestone::class, 'name')->where('project_id', $this->project()->id);
    }

    protected function project(): Project
    {
        return $this->route('project');
    }
}
