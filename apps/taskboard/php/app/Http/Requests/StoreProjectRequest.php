<?php

namespace App\Http\Requests;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Organization;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Exists;
use Illuminate\Validation\Validator;

class StoreProjectRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Project::class, $this->organization()]);
    }

    protected function prepareForValidation(): void
    {
        if (is_string($this->input('key'))) {
            $this->merge(['key' => strtoupper($this->input('key'))]);
        }
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'key' => [
                'required',
                'string',
                'regex:/^[A-Z]{2,6}$/',
                Rule::unique(Project::class)->where('organization_id', $this->organization()->id),
            ],
            ...static::detailRules($this->organization()),
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if (! $this->organization()->hasRoomForProject()) {
                    $validator->errors()->add('plan', 'Your plan\'s project limit has been reached.');
                }
            },
        ];
    }

    /**
     * Rules shared with UpdateProjectRequest.
     *
     * @return array<string, array<mixed>>
     */
    public static function detailRules(Organization $organization): array
    {
        return [
            'name' => ['required', 'string', 'max:100'],
            'description' => ['nullable', 'string', 'max:5000'],
            'visibility' => ['required', Rule::enum(Visibility::class)],
            'lead_id' => ['nullable', 'integer', static::assignableMember($organization)],
        ];
    }

    /**
     * A member of the organization who isn't a guest.
     */
    public static function assignableMember(Organization $organization): Exists
    {
        return Rule::exists('memberships', 'user_id')
            ->where('organization_id', $organization->id)
            ->whereNot('role', Role::Guest->value);
    }

    public function organization(): Organization
    {
        return $this->route('organization');
    }
}
