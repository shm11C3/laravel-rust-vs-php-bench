<?php

namespace App\Http\Requests;

use App\Enums\Role;
use App\Models\Membership;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Validator;

class UpdateMembershipRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', [$this->membership(), Role::tryFrom((string) $this->input('role'))]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'role' => ['required', Rule::enum(Role::class)],
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($this->enum('role', Role::class) !== Role::Owner && $this->membership()->isLastOwner()) {
                    $validator->errors()->add('role', 'The organization must keep at least one owner.');
                }
            },
        ];
    }

    public function membership(): Membership
    {
        return $this->route('membership');
    }
}
