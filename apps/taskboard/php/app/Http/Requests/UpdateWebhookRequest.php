<?php

namespace App\Http\Requests;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Support\Facades\Gate;

class UpdateWebhookRequest extends StoreWebhookRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->route('webhook'));
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            ...parent::rules(),
            'rotate_secret' => ['boolean'],
        ];
    }
}
