<?php

namespace App\Http\Requests;

use App\Enums\WebhookEvent;
use App\Models\Organization;
use App\Models\Webhook;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

class StoreWebhookRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Webhook::class, $this->organization()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'url' => ['required', 'string', 'max:2000', 'url:http,https'],
            'events' => ['required', 'list'],
            'events.*' => ['required', 'distinct', Rule::enum(WebhookEvent::class)],
            'enabled' => ['boolean'],
        ];
    }

    protected function organization(): Organization
    {
        return $this->route('organization');
    }
}
