<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Attachment;
use App\Models\Task;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class AttachmentPolicy
{
    use ChecksMembership;

    public function create(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, Role::Member, writes: true);
    }

    public function view(User $user, Attachment $attachment): Response
    {
        return $this->requireProjectRole($user, $attachment->task->project);
    }

    public function delete(User $user, Attachment $attachment): Response
    {
        return $this->inspectProject(
            $user,
            $attachment->task->project,
            true,
            fn (Role $role): bool => $attachment->user_id === $user->id || $role->atLeast(Role::Admin),
        );
    }
}
