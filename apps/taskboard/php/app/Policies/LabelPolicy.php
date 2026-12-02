<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Label;
use App\Models\Project;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class LabelPolicy
{
    use ChecksMembership;

    public function viewAny(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project);
    }

    public function create(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, Role::Member, writes: true);
    }

    public function update(User $user, Label $label): Response
    {
        return $this->requireProjectRole($user, $label->project, Role::Member, writes: true);
    }

    public function delete(User $user, Label $label): Response
    {
        return $this->requireProjectRole($user, $label->project, Role::Member, writes: true);
    }
}
