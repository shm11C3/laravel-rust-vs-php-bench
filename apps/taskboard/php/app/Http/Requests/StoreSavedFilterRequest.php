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
            'filters' => ['present', 'array:'.implode(',', TaskFilters::KEYS)],
            'filters.*' => ['nullable', 'string', 'max:200'],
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
