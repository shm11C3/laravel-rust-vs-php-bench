<?php

namespace App\Http\Requests;

use App\Models\Task;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Validator;

class StoreSubtaskRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->parent());
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'title' => ['required', 'string', 'max:200'],
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($this->parent()->parent_id !== null) {
                    $validator->errors()->add('parent', 'Subtasks cannot have subtasks of their own.');
                }
            },
        ];
    }

    public function parent(): Task
    {
        return $this->route('task');
    }
}
