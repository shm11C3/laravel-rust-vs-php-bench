<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class ProjectPolicy
{
    use ChecksMembership;

    public function viewAny(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization);
    }

    public function view(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project);
    }

    public function create(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Member);
    }

    public function update(User $user, Project $project): Response
    {
        return $this->requireProjectManager($user, $project);
    }

    /**
     * Archiving and restoring stay available on archived projects.
     */
    public function archive(User $user, Project $project): Response
    {
        return $this->requireProjectManager($user, $project, writes: false);
    }

    public function delete(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, Role::Admin);
    }

    /**
     * Tasks, labels, time entries, attachments and exports.
     */
    public function writeTasks(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, Role::Member, writes: true);
    }

    /**
     * Comments and watching are open to everyone who can see the project, guests included.
     */
    public function comment(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, writes: true);
    }

    public function viewReports(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, Role::Member);
    }
}
