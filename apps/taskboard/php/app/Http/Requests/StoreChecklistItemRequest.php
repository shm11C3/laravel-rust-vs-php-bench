<?php

namespace App\Http\Requests;

use App\Models\ChecklistItem;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

class StoreChecklistItemRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [ChecklistItem::class, $this->route('task')]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'body' => ['required', 'string', 'max:500'],
        ];
    }
}
