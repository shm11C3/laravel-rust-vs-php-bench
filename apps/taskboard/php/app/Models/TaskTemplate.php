<?php

namespace App\Models;

use App\Enums\Priority;
use Database\Factories\TaskTemplateFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * @property list<int> $label_ids
 * @property list<string> $checklist
 */
#[Fillable(['project_id', 'name', 'title', 'description', 'priority', 'estimate_minutes', 'label_ids', 'checklist'])]
class TaskTemplate extends Model
{
    /** @use HasFactory<TaskTemplateFactory> */
    use HasFactory;

    /**
     * @return BelongsTo<Project, $this>
     */
    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }

    /**
     * The fields a task created from this template starts with.
     *
     * @return array{title: string, description: string|null, priority: Priority, estimate_minutes: int|null}
     */
    public function taskAttributes(): array
    {
        return [
            'title' => $this->title,
            'description' => $this->description,
            'priority' => $this->priority,
            'estimate_minutes' => $this->estimate_minutes,
        ];
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'priority' => Priority::class,
            'estimate_minutes' => 'integer',
            'label_ids' => 'array',
            'checklist' => 'array',
        ];
    }
}
