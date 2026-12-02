<?php

namespace App\Http\Requests;

use App\Enums\Role;
use App\Models\Invitation;
use App\Models\Organization;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Validator;

class StoreInvitationRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Invitation::class, $this->organization()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'email' => ['required', 'string', 'email', 'max:255'],
            'role' => ['required', Rule::enum(Role::class)->only(Role::invitable())],
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                $alreadyMember = $this->organization()->members()
                    ->whereRaw('lower(users.email) = ?', [mb_strtolower((string) $this->input('email'))])
                    ->exists();

                if ($alreadyMember) {
                    $validator->errors()->add('email', 'This person is already a member of the organization.');
                }

                // A pending invitation to the same address is replaced, so its seat is reused.
                if (! $this->organization()->hasRoomForMember((string) $this->input('email'))) {
                    $validator->errors()->add('plan', 'Your plan\'s member limit has been reached.');
                }
            },
        ];
    }

    public function organization(): Organization
    {
        return $this->route('organization');
    }
}
