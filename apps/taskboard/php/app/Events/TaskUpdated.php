<?php

namespace App\Events;

use App\Models\Task;
use App\Models\User;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Foundation\Events\Dispatchable;
use Illuminate\Queue\SerializesModels;

class TaskUpdated implements ShouldDispatchAfterCommit
{
    use Dispatchable, SerializesModels;

    /**
     * @param  array<string, array<array-key, mixed>>  $changes  field => [before, after], and for custom fields
     *                                                           custom_fields => [field name => [before, after]]
     */
    public function __construct(public Task $task, public User $actor, public array $changes) {}
}
