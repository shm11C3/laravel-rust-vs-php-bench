<?php

namespace App\Http\Requests;

use App\Models\Project;
use App\Models\SavedFilter;
use App\Support\TaskFilters;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Validator;

class StoreSavedFilterRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('view', $this->project());
    }

    /**
     * An empty filters object is allowed: it stands for the default list of open tasks.
     *
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => [
                'required',
                'string',
                'max:50',
                Rule::unique(SavedFilter::class)->where('user_id', $this->user()->id)->where('project_id', $this->project()->id),
            ],
            'filters' => ['present', 'array'],
            'filters.*' => ['nullable', 'string', 'max:200'],
        ];
    }

    /**
     * Keys are the task list's filters, plus "cf.ID" for custom fields.
     *
     * @return list<callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                $keys = array_keys((array) $this->input('filters'));

                if (collect($keys)->contains(fn (int|string $key) => ! TaskFilters::isKey((string) $key))) {
                    $validator->errors()->add('filters', 'The filters contain an unknown key.');
                }
            },
        ];
    }

    /**
     * @return array<string, string>
     */
    public function filters(): array
    {
        return array_filter($this->validated('filters'), fn (?string $value) => $value !== null);
    }

    private function project(): Project
    {
        return $this->route('project');
    }
}
