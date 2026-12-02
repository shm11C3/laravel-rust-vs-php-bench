<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Comment;
use App\Models\Task;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class CommentPolicy
{
    use ChecksMembership;

    public function create(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, writes: true);
    }

    public function update(User $user, Comment $comment): Response
    {
        return $this->inspectProject(
            $user,
            $comment->task->project,
            true,
            fn (Role $role): bool => $comment->user_id === $user->id || $role->atLeast(Role::Admin),
        );
    }

    public function delete(User $user, Comment $comment): Response
    {
        return $this->update($user, $comment);
    }
}
