<?php

namespace App\Http\Requests;

use App\Models\Task;
use App\Rules\ProjectLabels;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

class UpdateTaskLabelsRequest extends FormRequest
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
            'label_ids' => ['present', 'array', new ProjectLabels($this->task()->project)],
        ];
    }

    /**
     * @return list<int>
     */
    public function labelIds(): array
    {
        return array_values(array_map(intval(...), $this->validated('label_ids')));
    }

    private function task(): Task
    {
        return $this->route('task');
    }
}
