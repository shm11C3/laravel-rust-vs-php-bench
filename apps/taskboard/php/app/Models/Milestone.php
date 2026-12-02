<?php

namespace App\Models;

use Database\Factories\MilestoneFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Scope;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Fillable(['project_id', 'name', 'description', 'starts_on', 'due_on', 'closed_at'])]
class Milestone extends Model
{
    /** @use HasFactory<MilestoneFactory> */
    use HasFactory;

    /**
     * @return BelongsTo<Project, $this>
     */
    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }

    /**
     * @return HasMany<Task, $this>
     */
    public function tasks(): HasMany
    {
        return $this->hasMany(Task::class);
    }

    /**
     * Open milestones first, then by due date (undated last).
     *
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function inListOrder(Builder $query): void
    {
        $query
            ->orderByRaw('closed_at is not null')
            ->orderByRaw('due_on is null')
            ->orderBy('due_on')
            ->orderBy('id');
    }

    /**
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function open(Builder $query): void
    {
        $query->whereNull('closed_at');
    }

    /**
     * Counts the tasks MilestoneResource reports as progress.
     *
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function withProgress(Builder $query): void
    {
        $query->withCount([
            'tasks',
            'tasks as done_tasks_count' => fn (Builder $query) => $query->whereNotNull('completed_at'),
        ]);
    }

    public function loadProgress(): static
    {
        return $this->loadCount([
            'tasks',
            'tasks as done_tasks_count' => fn (Builder $query) => $query->whereNotNull('completed_at'),
        ]);
    }

    public function isClosed(): bool
    {
        return $this->closed_at !== null;
    }

    /**
     * @return array{id: int, name: string}
     */
    public function toRef(): array
    {
        return ['id' => $this->id, 'name' => $this->name];
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'starts_on' => 'date:Y-m-d',
            'due_on' => 'date:Y-m-d',
            'closed_at' => 'datetime',
        ];
    }
}
