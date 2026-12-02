<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Task;
use App\Models\TimeEntry;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class TimeEntryPolicy
{
    use ChecksMembership;

    public function create(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, Role::Member, writes: true);
    }

    public function delete(User $user, TimeEntry $timeEntry): Response
    {
        return $this->inspectProject(
            $user,
            $timeEntry->task->project,
            true,
            fn (Role $role): bool => $timeEntry->user_id === $user->id || $role->atLeast(Role::Admin),
        );
    }
}
