<?php

namespace App\Policies;

use App\Models\Project;
use App\Models\ProjectMember;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class ProjectMemberPolicy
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

    public function delete(User $user, ProjectMember $projectMember): Response
    {
        return $this->requireProjectManager($user, $projectMember->project);
    }
}
