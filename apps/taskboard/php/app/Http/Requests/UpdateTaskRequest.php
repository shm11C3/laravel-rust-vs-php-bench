<?php

namespace App\Http\Requests;

use App\Enums\Priority;
use App\Enums\Recurrence;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

class UpdateTaskRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->route('task'));
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return StoreTaskRequest::detailRules();
    }

    /**
     * The edit form replaces every detail, so a missing priority or recurrence means "none".
     *
     * @return array<string, mixed>
     */
    public function taskAttributes(): array
    {
        return [
            ...$this->validated(),
            'priority' => $this->validated('priority') ?? Priority::None,
            'recurrence' => $this->validated('recurrence') ?? Recurrence::None,
        ];
    }
}
