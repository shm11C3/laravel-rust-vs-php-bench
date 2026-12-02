<?php

namespace App\Http\Requests;

use App\Enums\TokenAbility;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Carbon;
use Illuminate\Validation\Rule;

class StoreApiTokenRequest extends FormRequest
{
    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:50'],
            'abilities' => ['required', 'array', 'min:1'],
            'abilities.*' => ['required', 'distinct', Rule::enum(TokenAbility::class)],
            'expires_in_days' => ['nullable', 'integer', 'between:1,365'],
        ];
    }

    /**
     * @return list<string>
     */
    public function abilities(): array
    {
        return array_values($this->validated('abilities'));
    }

    public function expiresAt(): ?Carbon
    {
        $days = $this->validated('expires_in_days');

        return $days === null ? null : now()->addDays((int) $days);
    }
}
