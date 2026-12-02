<?php

namespace App\Http\Requests;

use App\Models\Label;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Unique;

class StoreLabelRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Label::class, $this->project()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:30', $this->uniqueName()],
            'color' => ['required', 'string', 'regex:/^#[0-9A-Fa-f]{6}$/'],
        ];
    }

    protected function uniqueName(): Unique
    {
        return Rule::unique(Label::class, 'name')->where('project_id', $this->project()->id);
    }

    protected function project(): Project
    {
        return $this->route('project');
    }
}
