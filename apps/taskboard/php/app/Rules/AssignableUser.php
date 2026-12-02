<?php

namespace App\Rules;

use App\Models\Project;
use Closure;
use Illuminate\Contracts\Validation\ValidationRule;

/**
 * A non-guest member of the project's organization who can see the project.
 */
class AssignableUser implements ValidationRule
{
    public function __construct(private readonly Project $project) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        if (filter_var($value, FILTER_VALIDATE_INT) === false || ! $this->project->assignees()->whereKey($value)->exists()) {
            $fail('The selected assignee cannot work on this project.');
        }
    }
}
