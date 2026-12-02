<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\TaskDependency;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class TaskDependencyPolicy
{
    use ChecksMembership;

    public function delete(User $user, TaskDependency $taskDependency): Response
    {
        return $this->requireProjectRole($user, $taskDependency->task->project, Role::Member, writes: true);
    }
}
