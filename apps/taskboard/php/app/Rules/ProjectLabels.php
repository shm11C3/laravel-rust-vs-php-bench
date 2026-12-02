<?php

namespace App\Rules;

use App\Models\Project;
use Closure;
use Illuminate\Contracts\Validation\ValidationRule;

/**
 * An array of label ids that all belong to the project.
 */
class ProjectLabels implements ValidationRule
{
    public function __construct(private readonly Project $project) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        $ids = is_array($value) ? array_unique($value) : null;

        if ($ids === null || array_filter($ids, fn ($id) => filter_var($id, FILTER_VALIDATE_INT) === false) !== []) {
            $fail('The :attribute must be a list of label ids.');

            return;
        }

        if ($this->project->labels()->whereKey($ids)->count() !== count($ids)) {
            $fail('Every label must belong to this project.');
        }
    }
}
