<?php

namespace App\Http\Requests\Api;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Http\Requests\StoreTaskRequest;
use App\Models\Task;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

/**
 * The web update's fields, each optional: only the fields sent are changed.
 */
class PatchTaskRequest extends FormRequest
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
        $rules = [
            ...StoreTaskRequest::detailRules(),
            'milestone_id' => StoreTaskRequest::milestoneRules($this->task()->project),
        ];

        return array_map(fn (array $fieldRules) => ['sometimes', ...$fieldRules], $rules);
    }

    /**
     * A null priority or recurrence means "none", as in the web form.
     *
     * @return array<string, mixed>
     */
    public function taskAttributes(): array
    {
        $attributes = $this->validated();

        foreach (['priority' => Priority::None, 'recurrence' => Recurrence::None] as $field => $default) {
            if (array_key_exists($field, $attributes)) {
                $attributes[$field] ??= $default;
            }
        }

        return $attributes;
    }

    private function task(): Task
    {
        return $this->route('task');
    }
}
