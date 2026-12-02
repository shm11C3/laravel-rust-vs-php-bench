<?php

namespace App\Http\Requests;

use App\Models\Invitation;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Validator;

class StoreInvitationAcceptanceRequest extends FormRequest
{
    private ?Invitation $invitation = null;

    public function authorize(): Response
    {
        return Gate::inspect('accept', Invitation::class);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'token' => ['required', 'string'],
        ];
    }

    /**
     * @return array<int, callable(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator) {
                if ($validator->errors()->has('token')) {
                    return;
                }

                if ($problem = $this->problemWith($this->invitation())) {
                    $validator->errors()->add('token', $problem);
                }
            },
        ];
    }

    public function invitation(): ?Invitation
    {
        return $this->invitation ??= Invitation::query()->firstWhere('token', (string) $this->input('token'));
    }

    private function problemWith(?Invitation $invitation): ?string
    {
        return match (true) {
            $invitation === null => 'This invitation is invalid.',
            $invitation->isAccepted() => 'This invitation has already been accepted.',
            $invitation->isExpired() => 'This invitation has expired.',
            ! $invitation->isFor($this->user()) => 'This invitation was sent to a different email address.',
            $invitation->organization->hasMember($this->user()) => 'You are already a member of this organization.',
            ! $invitation->organization->hasRoomForMember($invitation->email) => 'This organization has no free seats on its plan.',
            default => null,
        };
    }
}
