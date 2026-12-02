<?php

namespace App\Http\Requests;

use App\Enums\CustomFieldKind;
use App\Models\CustomField;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rules\Unique;

/**
 * Like creating, except that the kind is fixed and an omitted "required" keeps its value.
 */
class UpdateCustomFieldRequest extends StoreCustomFieldRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->customField());
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:50', $this->uniqueName()],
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
            'options' => $this->options(),
            'required' => $this->has('required') ? $this->boolean('required') : $this->customField()->required,
        ];
    }

    protected function kind(): CustomFieldKind
    {
        return $this->customField()->kind;
    }

    protected function uniqueName(): Unique
    {
        return parent::uniqueName()->ignore($this->customField());
    }

    protected function project(): Project
    {
        return $this->customField()->project;
    }

    private function customField(): CustomField
    {
        return $this->route('custom_field');
    }
}
