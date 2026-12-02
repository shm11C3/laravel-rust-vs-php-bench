<?php

namespace App\Http\Requests;

use App\Models\Column;
use App\Models\Task;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

class MoveTaskRequest extends FormRequest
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
            'column_id' => ['required', 'integer', Rule::exists('columns', 'id')->where('project_id', $this->task()->project_id)],
            'position' => ['nullable', 'integer', 'min:0'],
        ];
    }

    public function column(): Column
    {
        return Column::query()->findOrFail($this->validated('column_id'));
    }

    public function position(): ?int
    {
        return $this->validated('position');
    }

    public function task(): Task
    {
        return $this->route('task');
    }
}
