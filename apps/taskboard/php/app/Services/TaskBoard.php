<?php

namespace App\Services;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Events\TaskAssigned;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Events\TaskReopened;
use App\Events\TaskUpdated;
use App\Models\Attachment;
use App\Models\Column;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Support\Ordering;
use BackedEnum;
use Carbon\CarbonInterface;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;

/**
 * Board rules shared by the task endpoints and automation rules:
 * numbering, column placement, WIP limits, completion and recurrence.
 */
class TaskBoard
{
    /**
     * A task created straight into a done column starts out completed (without TaskCompleted or a recurrence).
     *
     * @param  array<string, mixed>  $attributes  validated task fields; column_id defaults to the first column
     * @param  list<int>  $labelIds
     */
    public function create(Project $project, User $actor, array $attributes, array $labelIds = [], bool $enforceWip = true): Task
    {
        return DB::transaction(function () use ($project, $actor, $attributes, $labelIds, $enforceWip) {
            $column = $project->columns()
                ->lockForUpdate()
                ->when($attributes['column_id'] ?? null, fn ($query, int $id) => $query->whereKey($id))
                ->firstOrFail();

            if ($enforceWip && $column->wipLimitReached()) {
                throw $this->wipLimitError();
            }

            $task = $project->tasks()->create([
                ...$attributes,
                'priority' => $attributes['priority'] ?? Priority::None,
                'recurrence' => $attributes['recurrence'] ?? Recurrence::None,
                'number' => $project->claimNextTaskNumber(),
                'column_id' => $column->id,
                'position' => $column->nextTaskPosition(),
                'reporter_id' => $actor->id,
                'completed_at' => $column->is_done ? now() : null,
            ]);

            $task->labels()->sync($labelIds);
            $task->watchers()->attach($actor);

            TaskCreated::dispatch($task, $actor);

            if ($task->assignee_id !== null && $task->assignee_id !== $actor->id) {
                TaskAssigned::dispatch($task, $actor, null, $task->assignee_id);
            }

            return $task;
        });
    }

    /**
     * Fields left out keep their values.
     *
     * @param  array<string, mixed>  $attributes
     */
    public function update(Task $task, User $actor, array $attributes): void
    {
        $task->fill($attributes);

        $changes = [];
        foreach (array_keys($task->getDirty()) as $field) {
            $changes[$field] = [self::plain($task->getOriginal($field)), self::plain($task->getAttribute($field))];
        }

        $task->save();

        if ($changes !== []) {
            TaskUpdated::dispatch($task, $actor, $changes);
        }
    }

    /**
     * Moves the task to a position (null = last) in a column of its project. Entering a
     * done column completes the task (refused while it is blocked); leaving one reopens it.
     */
    public function move(Task $task, Column $to, ?int $position, User $actor, bool $enforceWip = true): void
    {
        DB::transaction(function () use ($task, $to, $position, $actor, $enforceWip) {
            $from = $task->column;
            $changesColumn = $from->isNot($to);

            if ($this->moveWouldCompleteBlocked($task, $to)) {
                throw ValidationException::withMessages([
                    'column_id' => 'This task is blocked by unfinished tasks.',
                ]);
            }

            if ($changesColumn && $enforceWip && $to->wipLimitReached()) {
                throw $this->wipLimitError();
            }

            $this->place($task, $to, $position);

            if ($changesColumn) {
                TaskMoved::dispatch($task, $actor, $from->id, $to->id);
            }

            if ($to->is_done && ! $task->isCompleted()) {
                $this->markCompleted($task, $actor);
            } elseif ($changesColumn && $from->is_done && ! $to->is_done && $task->isCompleted()) {
                $this->markReopened($task, $actor);
            }
        });
    }

    public function assign(Task $task, ?int $assigneeId, User $actor): void
    {
        $previous = $task->assignee_id;

        if ($previous === $assigneeId) {
            return;
        }

        $task->update(['assignee_id' => $assigneeId]);

        TaskAssigned::dispatch($task, $actor, $previous, $assigneeId);
    }

    /**
     * Whether moving the task to the column would complete it while a blocker is still open.
     */
    public function moveWouldCompleteBlocked(Task $task, Column $to): bool
    {
        return $to->is_done && ! $task->isCompleted() && $task->isBlocked();
    }

    /**
     * Completes the task, moving it to the end of the first done column when it isn't in one.
     * A task with open blockers can't be completed.
     */
    public function complete(Task $task, User $actor): void
    {
        if ($task->isCompleted()) {
            return;
        }

        if ($task->isBlocked()) {
            throw ValidationException::withMessages([
                'task' => 'This task is blocked by unfinished tasks.',
            ]);
        }

        DB::transaction(function () use ($task, $actor) {
            $done = $task->column->is_done ? null : $task->project->firstColumn(done: true);

            if ($done !== null) {
                $this->place($task, $done, null);
            }

            $this->markCompleted($task, $actor);
        });
    }

    /**
     * Reopens the task, moving it out of a done column to the end of the first open column.
     */
    public function reopen(Task $task, User $actor): void
    {
        if (! $task->isCompleted()) {
            return;
        }

        DB::transaction(function () use ($task, $actor) {
            $open = $task->column->is_done ? $task->project->firstColumn(done: false) : null;

            if ($open !== null) {
                $this->place($task, $open, null);
            }

            $this->markReopened($task, $actor);
        });
    }

    /**
     * @param  list<int>  $labelIds
     */
    public function syncLabels(Task $task, array $labelIds, User $actor): void
    {
        $before = $task->labels()->pluck('labels.id')->sort()->values()->all();

        $task->labels()->sync($labelIds);

        $after = collect($labelIds)->map(fn ($id) => (int) $id)->unique()->sort()->values()->all();

        if ($before !== $after) {
            TaskUpdated::dispatch($task, $actor, ['labels' => [$before, $after]]);
        }
    }

    /**
     * Sets or (with null) clears values of the project's custom fields, given validated values keyed by
     * field id. The changed ones are reported by field name as TaskUpdated's custom_fields change.
     *
     * @param  array<array-key, string|int|float|null>  $values
     */
    public function setCustomFieldValues(Task $task, array $values, User $actor): void
    {
        $fields = $task->project->customFields()->whereKey(array_keys($values))->get();
        $current = $task->customFieldValues()->pluck('value', 'custom_field_id');
        $changes = [];

        DB::transaction(function () use ($task, $values, $fields, $current, &$changes) {
            foreach ($fields as $field) {
                $before = $current[$field->id] ?? null;
                $after = $values[$field->id] === null ? null : (string) $values[$field->id];

                if ($before === $after) {
                    continue;
                }

                $after === null
                    ? $task->customFieldValues()->where('custom_field_id', $field->id)->delete()
                    : $task->customFieldValues()->updateOrCreate(['custom_field_id' => $field->id], ['value' => $after]);

                $changes[$field->name] = [$before, $after];
            }
        });

        if ($changes !== []) {
            TaskUpdated::dispatch($task, $actor, ['custom_fields' => $changes]);
        }
    }

    /**
     * Deletes the task with its subtasks, closes the gaps they leave and removes their files.
     */
    public function delete(Task $task): void
    {
        $tasks = $task->subtasks()->get()->push($task);
        $paths = Attachment::query()->whereIn('task_id', $tasks->modelKeys())->pluck('path')->all();

        DB::transaction(function () use ($task, $tasks) {
            $task->delete();

            foreach ($tasks->pluck('column_id')->unique() as $columnId) {
                Task::resequence(Column::query()->findOrFail($columnId)->orderedTaskIds());
            }
        });

        Storage::disk('local')->delete($paths);
    }

    private function place(Task $task, Column $to, ?int $position): void
    {
        $from = $task->column;

        if ($from->isNot($to)) {
            $task->update(['column_id' => $to->id]);
            Task::resequence(Ordering::without($from->orderedTaskIds(), $task->id));
        }

        Task::resequence(Ordering::move($to->orderedTaskIds(), $task->id, $position));

        $task->refresh();
    }

    private function markCompleted(Task $task, User $actor): void
    {
        $task->update(['completed_at' => now()]);

        if ($task->recurrence !== Recurrence::None) {
            $this->scheduleNextOccurrence($task, $actor);
        }

        TaskCompleted::dispatch($task, $actor);
    }

    private function markReopened(Task $task, User $actor): void
    {
        $task->update(['completed_at' => null]);

        TaskReopened::dispatch($task, $actor);
    }

    private function scheduleNextOccurrence(Task $task, User $actor): Task
    {
        $column = $task->project->firstColumn(done: false) ?? $task->column;

        return $this->create($task->project, $actor, [
            'column_id' => $column->id,
            'title' => $task->title,
            'description' => $task->description,
            'priority' => $task->priority,
            'assignee_id' => $task->assignee_id,
            'recurrence' => $task->recurrence,
            'estimate_minutes' => $task->estimate_minutes,
            'due_on' => $task->recurrence->nextDueAfter($task->due_on ?? $actor->today()),
        ], $task->labels()->pluck('labels.id')->all(), enforceWip: false);
    }

    private function wipLimitError(): ValidationException
    {
        return ValidationException::withMessages([
            'column_id' => 'This column has reached its WIP limit.',
        ]);
    }

    private static function plain(mixed $value): mixed
    {
        return match (true) {
            $value instanceof BackedEnum => $value->value,
            $value instanceof CarbonInterface => $value->toDateString(),
            default => $value,
        };
    }
}
