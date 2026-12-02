<?php

namespace App\Http\Requests;

use App\Support\TaskFilters;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

class StoreExportRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('writeTasks', $this->route('project'));
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'status' => ['nullable', Rule::in(TaskFilters::STATUSES)],
        ];
    }

    public function status(): string
    {
        return $this->validated('status') ?? 'all';
    }
}
