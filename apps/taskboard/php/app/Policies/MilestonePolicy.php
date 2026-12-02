<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Milestone;
use App\Models\Project;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class MilestonePolicy
{
    use ChecksMembership;

    public function viewAny(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project);
    }

    public function view(User $user, Milestone $milestone): Response
    {
        return $this->requireProjectRole($user, $milestone->project);
    }

    public function create(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, Role::Member, writes: true);
    }

    /**
     * Also covers closing and reopening.
     */
    public function update(User $user, Milestone $milestone): Response
    {
        return $this->requireProjectRole($user, $milestone->project, Role::Member, writes: true);
    }

    public function delete(User $user, Milestone $milestone): Response
    {
        return $this->requireProjectRole($user, $milestone->project, Role::Member, writes: true);
    }
}
