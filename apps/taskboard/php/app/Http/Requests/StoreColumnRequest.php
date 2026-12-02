<?php

namespace App\Http\Requests;

use App\Models\Column;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;

class StoreColumnRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [Column::class, $this->route('project')]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:50'],
            'wip_limit' => ['nullable', 'integer', 'between:1,999'],
            'is_done' => ['sometimes', 'boolean'],
        ];
    }
}
