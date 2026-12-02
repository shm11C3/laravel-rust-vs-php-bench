<?php

namespace App\Http\Requests;

use App\Models\Milestone;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rules\Unique;

class UpdateMilestoneRequest extends StoreMilestoneRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('update', $this->milestone());
    }

    protected function uniqueName(): Unique
    {
        return parent::uniqueName()->ignore($this->milestone());
    }

    protected function project(): Project
    {
        return $this->milestone()->project;
    }

    private function milestone(): Milestone
    {
        return $this->route('milestone');
    }
}
