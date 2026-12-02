<?php

namespace App\Http\Requests;

use App\Enums\CustomFieldKind;
use App\Models\CustomField;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Unique;

/**
 * Options are only read for select fields; other kinds store none.
 */
class StoreCustomFieldRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [CustomField::class, $this->project()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:50', $this->uniqueName()],
            'kind' => ['required', Rule::enum(CustomFieldKind::class)],
            'required' => ['boolean'],
            ...$this->kind() === CustomFieldKind::Select ? self::optionRules() : [],
        ];
    }

    /**
     * @return array<string, mixed>
     */
    public function field(): array
    {
        return [
            'name' => $this->validated('name'),
            'kind' => $this->kind(),
            'options' => $this->options(),
            'required' => $this->boolean('required'),
        ];
    }

    /**
     * @return list<string>|null
     */
    protected function options(): ?array
    {
        return $this->kind() === CustomFieldKind::Select ? array_values($this->validated('options')) : null;
    }

    protected function kind(): ?CustomFieldKind
    {
        return $this->enum('kind', CustomFieldKind::class);
    }

    protected function uniqueName(): Unique
    {
        return Rule::unique(CustomField::class)->where('project_id', $this->project()->id);
    }

    /**
     * @return array<string, list<string>>
     */
    protected static function optionRules(): array
    {
        return [
            'options' => ['required', 'list', 'min:1', 'max:50'],
            'options.*' => ['required', 'string', 'max:50', 'distinct'],
        ];
    }

    protected function project(): Project
    {
        return $this->route('project');
    }
}
