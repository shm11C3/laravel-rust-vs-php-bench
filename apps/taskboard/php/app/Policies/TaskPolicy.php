<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class TaskPolicy
{
    use ChecksMembership;

    public function view(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project);
    }

    public function create(User $user, Project $project): Response
    {
        return $this->requireProjectRole($user, $project, Role::Member, writes: true);
    }

    public function update(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, Role::Member, writes: true);
    }

    public function delete(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, Role::Member, writes: true);
    }

    public function comment(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, writes: true);
    }
}
