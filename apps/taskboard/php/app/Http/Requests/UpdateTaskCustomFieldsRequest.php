<?php

namespace App\Http\Requests;

use App\Models\CustomField;
use App\Models\Task;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Validator;

/**
 * values maps field ids to new values; fields left out keep theirs. Each value is checked against
 * its field's kind, and an empty string counts as null (clearing the value).
 */
class UpdateTaskCustomFieldsRequest extends FormRequest
{
    /** @var Collection<int, CustomField>|null */
    private ?Collection $fields = null;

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
            'values' => ['present', 'array'],
        ];
    }

    /**
     * @return list<callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($validator->errors()->has('values')) {
                    return;
                }

                foreach ($this->values() as $id => $value) {
                    $field = $this->fields()->get($id);
                    $problem = $field === null ? 'The selected field is invalid.' : $field->problemWith($value);

                    if ($problem !== null) {
                        $validator->errors()->add("values.{$id}", $problem);
                    }
                }
            },
        ];
    }

    /**
     * The submitted values keyed by field id, with empty strings as null.
     *
     * @return array<array-key, mixed>
     */
    public function values(): array
    {
        return array_map(fn (mixed $value) => $value === '' ? null : $value, (array) $this->input('values'));
    }

    /**
     * The task project's fields keyed by id.
     *
     * @return Collection<int, CustomField>
     */
    public function fields(): Collection
    {
        return $this->fields ??= $this->task()->project->customFields()->get()->keyBy('id');
    }

    private function task(): Task
    {
        return $this->route('task');
    }
}
