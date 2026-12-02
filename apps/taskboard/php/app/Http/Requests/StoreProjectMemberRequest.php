<?php

namespace App\Http\Requests;

use App\Models\Project;
use App\Models\ProjectMember;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

class StoreProjectMemberRequest extends FormRequest
{
    public function authorize(): Response
    {
        return Gate::inspect('create', [ProjectMember::class, $this->project()]);
    }

    /**
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'user_id' => [
                'required',
                'integer',
                Rule::exists('memberships', 'user_id')->where('organization_id', $this->project()->organization_id),
                Rule::unique(ProjectMember::class)->where('project_id', $this->project()->id),
            ],
        ];
    }

    public function project(): Project
    {
        return $this->route('project');
    }
}
