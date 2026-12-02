<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Project;
use App\Models\TaskTemplate;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class TaskTemplatePolicy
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

    public function update(User $user, TaskTemplate $taskTemplate): Response
    {
        return $this->requireProjectRole($user, $taskTemplate->project, Role::Member, writes: true);
    }

    public function delete(User $user, TaskTemplate $taskTemplate): Response
    {
        return $this->requireProjectRole($user, $taskTemplate->project, Role::Member, writes: true);
    }

    /**
     * Creating a task from the template.
     */
    public function use(User $user, TaskTemplate $taskTemplate): Response
    {
        return $this->requireProjectRole($user, $taskTemplate->project, Role::Member, writes: true);
    }
}
