<?php

namespace App\Models;

use Database\Factories\TaskDependencyFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * The task can't be completed until the task it is blocked by is.
 */
#[Fillable(['task_id', 'blocked_by_id'])]
class TaskDependency extends Model
{
    /** @use HasFactory<TaskDependencyFactory> */
    use HasFactory;

    /**
     * @return BelongsTo<Task, $this>
     */
    public function task(): BelongsTo
    {
        return $this->belongsTo(Task::class);
    }

    /**
     * @return BelongsTo<Task, $this>
     */
    public function blocker(): BelongsTo
    {
        return $this->belongsTo(Task::class, 'blocked_by_id');
    }
}
