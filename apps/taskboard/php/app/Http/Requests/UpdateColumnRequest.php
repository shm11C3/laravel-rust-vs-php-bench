<?php

namespace App\Http\Requests;

use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;

class UpdateColumnRequest extends StoreColumnRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->route('column'));
    }
}
