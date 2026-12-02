<?php

namespace App\Http\Requests;

use App\Models\Label;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rules\Unique;

class UpdateLabelRequest extends StoreLabelRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->label());
    }

    protected function uniqueName(): Unique
    {
        return parent::uniqueName()->ignore($this->label());
    }

    protected function project(): Project
    {
        return $this->label()->project;
    }

    private function label(): Label
    {
        return $this->route('label');
    }
}
