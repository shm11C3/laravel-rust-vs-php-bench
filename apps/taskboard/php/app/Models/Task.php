<?php

namespace App\Models;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Events\CommentPosted;
use App\Models\Concerns\HasPosition;
use Database\Factories\TaskFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Scope;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Casts\Attribute;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Facades\DB;

/**
 * @property-read string $key e.g. "WEB-12"
 */
#[Fillable([
    'project_id', 'column_id', 'number', 'title', 'description', 'priority', 'assignee_id', 'reporter_id',
    'parent_id', 'due_on', 'estimate_minutes', 'position', 'completed_at', 'recurrence',
])]
class Task extends Model
{
    /** @use HasFactory<TaskFactory> */
    use HasFactory, HasPosition;

    /**
     * @return BelongsTo<Project, $this>
     */
    public function project(): BelongsTo
    {
        return $this->belongsTo(Project::class);
    }

    /**
     * @return BelongsTo<Column, $this>
     */
    public function column(): BelongsTo
    {
        return $this->belongsTo(Column::class);
    }

    /**
     * @return BelongsTo<User, $this>
     */
    public function assignee(): BelongsTo
    {
        return $this->belongsTo(User::class, 'assignee_id');
    }

    /**
     * @return BelongsTo<User, $this>
     */
    public function reporter(): BelongsTo
    {
        return $this->belongsTo(User::class, 'reporter_id');
    }

    /**
     * @return BelongsTo<Task, $this>
     */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(Task::class, 'parent_id');
    }

    /**
     * @return HasMany<Task, $this>
     */
    public function subtasks(): HasMany
    {
        return $this->hasMany(Task::class, 'parent_id');
    }

    /**
     * @return BelongsToMany<Label, $this>
     */
    public function labels(): BelongsToMany
    {
        return $this->belongsToMany(Label::class, 'task_labels')->orderBy('name');
    }

    /**
     * @return HasMany<ChecklistItem, $this>
     */
    public function checklistItems(): HasMany
    {
        return $this->hasMany(ChecklistItem::class)->orderBy('position')->orderBy('id');
    }

    /**
     * @return HasMany<Comment, $this>
     */
    public function comments(): HasMany
    {
        return $this->hasMany(Comment::class);
    }

    /**
     * @return HasMany<Attachment, $this>
     */
    public function attachments(): HasMany
    {
        return $this->hasMany(Attachment::class);
    }

    /**
     * @return HasMany<TimeEntry, $this>
     */
    public function timeEntries(): HasMany
    {
        return $this->hasMany(TimeEntry::class);
    }

    /**
     * @return BelongsToMany<User, $this>
     */
    public function watchers(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'watchers')->withTimestamps();
    }

    /**
     * @return HasMany<Activity, $this>
     */
    public function activities(): HasMany
    {
        return $this->hasMany(Activity::class);
    }

    /**
     * Eager loads everything a TaskSummary needs.
     *
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function withSummary(Builder $query): void
    {
        $query
            ->with(['project:id,key', 'assignee:id,name', 'labels:id,name,color'])
            ->withCount(['subtasks', 'comments']);
    }

    /**
     * Loads what TaskSummaryResource renders, like the withSummary() scope does for queries.
     */
    public function loadSummary(): static
    {
        return $this
            ->loadMissing('project')
            ->load(['assignee:id,name', 'labels:id,name,color'])
            ->loadCount(['subtasks', 'comments']);
    }

    /**
     * Loads what TaskDetailResource renders.
     */
    public function loadDetail(): static
    {
        return $this->loadSummary()->load(['reporter:id,name', 'column:id,name', 'parent.project:id,key']);
    }

    /**
     * @param  Builder<self>  $query
     */
    #[Scope]
    protected function open(Builder $query): void
    {
        $query->whereNull('completed_at');
    }

    protected function key(): Attribute
    {
        return Attribute::get(fn (): string => sprintf('%s-%d', $this->project->key, $this->number));
    }

    /**
     * Posts a comment, records its mentions and makes the author a watcher.
     */
    public function postComment(User $author, string $body): Comment
    {
        return DB::transaction(function () use ($author, $body) {
            $comment = $this->comments()->create(['user_id' => $author->id, 'body' => $body]);

            $mentioned = $comment->syncMentions();
            $this->watchers()->syncWithoutDetaching([$author->id]);

            CommentPosted::dispatch($comment, $mentioned);

            return $comment;
        });
    }

    public function isCompleted(): bool
    {
        return $this->completed_at !== null;
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'number' => 'integer',
            'priority' => Priority::class,
            'recurrence' => Recurrence::class,
            'due_on' => 'date:Y-m-d',
            'estimate_minutes' => 'integer',
            'position' => 'integer',
            'completed_at' => 'datetime',
        ];
    }
}
