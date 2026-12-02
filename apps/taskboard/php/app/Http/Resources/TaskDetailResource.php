<?php

namespace App\Http\Resources;

use App\Models\Task;
use Illuminate\Http\Request;

/**
 * Expects the relations loaded by Task::loadDetail().
 *
 * @mixin Task
 */
class TaskDetailResource extends TaskSummaryResource
{
    /**
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        return [
            ...parent::toArray($request),
            'description' => $this->description,
            'estimate_minutes' => $this->estimate_minutes,
            'recurrence' => $this->recurrence,
            'reporter' => $this->reporter?->toRef(),
            'parent' => $this->parent === null ? null : [
                'id' => $this->parent->id,
                'key' => $this->parent->key,
                'title' => $this->parent->title,
            ],
            'column' => ['id' => $this->column->id, 'name' => $this->column->name],
            'custom_fields' => $this->customFieldEntries(),
        ];
    }
}
