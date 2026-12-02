<?php

namespace App\Http\Requests;

use App\Enums\Plan;
use App\Models\Organization;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

class StoreOrganizationRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', Organization::class);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:100'],
            'plan' => ['nullable', Rule::enum(Plan::class)],
        ];
    }
}
