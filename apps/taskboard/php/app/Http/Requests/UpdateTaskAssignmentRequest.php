<?php

namespace App\Http\Requests;

use App\Models\Task;
use App\Rules\AssignableUser;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

class UpdateTaskAssignmentRequest extends FormRequest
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
            'assignee_id' => ['nullable', 'bail', 'integer', new AssignableUser($this->task()->project)],
        ];
    }

    public function assigneeId(): ?int
    {
        $id = $this->validated('assignee_id');

        return $id === null ? null : (int) $id;
    }

    private function task(): Task
    {
        return $this->route('task');
    }
}
