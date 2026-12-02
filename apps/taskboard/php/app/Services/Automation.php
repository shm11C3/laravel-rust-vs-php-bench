<?php

namespace App\Services;

use App\Enums\AutomationAction;
use App\Enums\AutomationTrigger;
use App\Enums\Priority;
use App\Models\AutomationRule;
use App\Models\Task;
use App\Models\User;
use App\Support\AutomationConditions;
use Illuminate\Container\Attributes\Singleton;

/**
 * Runs automation rules. A singleton, because it tracks how deeply rules are nested: events
 * raised by a rule's actions run the matching rules once more, and no further.
 */
#[Singleton]
class Automation
{
    private const MAX_DEPTH = 1;

    private int $depth = 0;

    public function __construct(private readonly TaskBoard $board) {}

    /**
     * Evaluates the project's enabled rules for the trigger in id order. Each rule sees the
     * task as the rules before it left it; the actions of every matching rule run in order.
     */
    public function run(AutomationTrigger $trigger, Task $task, User $actor): void
    {
        if ($this->depth > self::MAX_DEPTH) {
            return;
        }

        $rules = AutomationRule::query()
            ->where('project_id', $task->project_id)
            ->where('trigger', $trigger)
            ->where('enabled', true)
            ->orderBy('id')
            ->get();

        $this->depth++;

        try {
            foreach ($rules as $rule) {
                $task = $task->fresh();

                if ($task === null) {
                    return;
                }

                if (AutomationConditions::match($rule->conditions, $this->facts($task))) {
                    foreach ($rule->actions as $action) {
                        $this->perform(AutomationAction::from($action['type']), $action['value'] ?? null, $task, $actor);
                    }
                }
            }
        } finally {
            $this->depth--;
        }
    }

    /**
     * Actions whose target has gone (a deleted label or column, an assignee who can no longer
     * work on the project) are skipped, and so are moves that would complete a blocked task.
     */
    private function perform(AutomationAction $action, int|string|null $value, Task $task, User $actor): void
    {
        switch ($action) {
            case AutomationAction::SetAssignee:
                if ($value === null || $task->project->assignees()->whereKey($value)->exists()) {
                    $this->board->assign($task, $value === null ? null : (int) $value, $actor);
                }
                break;

            case AutomationAction::AddLabel:
                if ($task->project->labels()->whereKey($value)->exists()) {
                    $this->board->syncLabels($task, [...$this->labelIds($task), (int) $value], $actor);
                }
                break;

            case AutomationAction::SetPriority:
                $this->board->update($task, $actor, ['priority' => Priority::from((string) $value)]);
                break;

            case AutomationAction::MoveToColumn:
                $column = $task->project->columns()->find($value);

                if ($column !== null && $column->id !== $task->column_id && ! $this->board->moveWouldCompleteBlocked($task, $column)) {
                    $this->board->move($task, $column, null, $actor, enforceWip: false);
                }
                break;

            case AutomationAction::PostComment:
                $task->postComment($actor, (string) $value);
                break;
        }
    }

    /**
     * @return array{priority: string, label_ids: list<int>, column_id: int, assignee_id: int|null}
     */
    private function facts(Task $task): array
    {
        return [
            'priority' => $task->priority->value,
            'label_ids' => $this->labelIds($task),
            'column_id' => $task->column_id,
            'assignee_id' => $task->assignee_id,
        ];
    }

    /**
     * @return list<int>
     */
    private function labelIds(Task $task): array
    {
        return $task->labels()->pluck('labels.id')->all();
    }
}
