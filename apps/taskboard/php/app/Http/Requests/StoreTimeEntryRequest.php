<?php

namespace App\Http\Requests;

use App\Models\TimeEntry;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

class StoreTimeEntryRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [TimeEntry::class, $this->route('task')]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'spent_on' => ['required', 'date'],
            'minutes' => ['required', 'integer', 'between:1,1440'],
            'note' => ['nullable', 'string', 'max:500'],
        ];
    }
}
