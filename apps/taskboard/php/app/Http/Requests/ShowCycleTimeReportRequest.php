<?php

namespace App\Http\Requests;

use App\Models\Organization;
use App\Models\Project;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

/**
 * The time report's period rules with a default of the last 12 weeks, plus an optional project.
 */
class ShowCycleTimeReportRequest extends ShowTimeReportRequest
{
    public const DEFAULT_DAYS = 84;

    public function authorize(): Response
    {
        return Gate::inspect('viewReports', $this->organization());
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            ...parent::rules(),
            'project_id' => ['nullable', 'integer', Rule::exists(Project::class, 'id')->where('organization_id', $this->organization()->id)],
        ];
    }

    public function projectId(): ?int
    {
        return $this->filled('project_id') ? $this->integer('project_id') : null;
    }

    private function organization(): Organization
    {
        return $this->route('organization');
    }
}
