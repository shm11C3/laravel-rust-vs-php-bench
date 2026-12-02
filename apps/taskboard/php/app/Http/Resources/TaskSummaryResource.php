<?php

namespace App\Http\Resources;

use App\Models\Label;
use App\Models\Task;
use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

/**
 * Expects the relations loaded by Task::withSummary().
 *
 * @mixin Task
 */
class TaskSummaryResource extends JsonResource
{
    /**
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        return [
            'id' => $this->id,
            'number' => $this->number,
            'key' => $this->key,
            'title' => $this->title,
            'priority' => $this->priority,
            'column_id' => $this->column_id,
            'assignee' => $this->assignee?->toRef(),
            'due_on' => $this->due_on?->toDateString(),
            'position' => $this->position,
            'completed_at' => $this->completed_at,
            'parent_id' => $this->parent_id,
            'milestone_id' => $this->milestone_id,
            'labels' => $this->labels->map(fn (Label $label) => $label->toRef())->all(),
            'subtasks_count' => $this->subtasks_count,
            'comments_count' => $this->comments_count,
        ];
    }
}
