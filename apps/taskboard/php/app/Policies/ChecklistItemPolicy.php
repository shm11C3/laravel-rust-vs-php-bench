<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\ChecklistItem;
use App\Models\Task;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class ChecklistItemPolicy
{
    use ChecksMembership;

    public function create(User $user, Task $task): Response
    {
        return $this->requireProjectRole($user, $task->project, Role::Member, writes: true);
    }

    public function update(User $user, ChecklistItem $checklistItem): Response
    {
        return $this->requireProjectRole($user, $checklistItem->task->project, Role::Member, writes: true);
    }

    public function delete(User $user, ChecklistItem $checklistItem): Response
    {
        return $this->update($user, $checklistItem);
    }
}
