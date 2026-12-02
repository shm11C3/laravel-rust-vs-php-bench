<?php

namespace App\Http\Requests;

use App\Models\Project;
use App\Models\TaskTemplate;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rules\Unique;

class UpdateTaskTemplateRequest extends StoreTaskTemplateRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->template());
    }

    protected function uniqueName(): Unique
    {
        return parent::uniqueName()->ignore($this->template());
    }

    protected function project(): Project
    {
        return $this->template()->project;
    }

    private function template(): TaskTemplate
    {
        return $this->route('template');
    }
}
