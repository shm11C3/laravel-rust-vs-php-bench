<?php

namespace App\Policies;

use App\Models\CustomField;
use App\Models\Project;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class CustomFieldPolicy
{
    use ChecksMembership;

    public function viewAny(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project);
    }

    public function create(User $user, Project $project): Response
    {
        return $this->requireProjectManager($user, $project);
    }

    public function update(User $user, CustomField $customField): Response
    {
        return $this->requireProjectManager($user, $customField->project);
    }

    public function delete(User $user, CustomField $customField): Response
    {
        return $this->requireProjectManager($user, $customField->project);
    }
}
