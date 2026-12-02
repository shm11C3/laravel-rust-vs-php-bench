<?php

namespace App\Support;

use App\Enums\ConditionField;
use App\Enums\ConditionOperator;
use App\Enums\Priority;

/**
 * Decides whether a task satisfies every condition of an automation rule.
 *
 * @phpstan-type Condition array{field: string, operator: string, value?: int|string|null}
 * @phpstan-type TaskFacts array{priority: string, label_ids: list<int>, column_id: int, assignee_id: int|null}
 */
final class AutomationConditions
{
    /**
     * @param  list<Condition>  $conditions
     * @param  TaskFacts  $task
     */
    public static function match(array $conditions, array $task): bool
    {
        foreach ($conditions as $condition) {
            if (! self::holds($condition, $task)) {
                return false;
            }
        }

        return true;
    }

    /**
     * @param  Condition  $condition
     * @param  TaskFacts  $task
     */
    private static function holds(array $condition, array $task): bool
    {
        $field = ConditionField::from($condition['field']);
        $value = $condition['value'] ?? null;

        return match (ConditionOperator::from($condition['operator'])) {
            ConditionOperator::Is => self::equals($field, $value, $task),
            ConditionOperator::IsNot => ! self::equals($field, $value, $task),
            ConditionOperator::IsSet => self::present($field, $task),
            ConditionOperator::IsNotSet => ! self::present($field, $task),
        };
    }

    /**
     * Labels match when the task carries the label; an assignee value of null means "nobody".
     *
     * @param  TaskFacts  $task
     */
    private static function equals(ConditionField $field, int|string|null $value, array $task): bool
    {
        return match ($field) {
            ConditionField::Priority => $task['priority'] === $value,
            ConditionField::Label => in_array((int) $value, $task['label_ids'], true),
            ConditionField::Column => $task['column_id'] === (int) $value,
            ConditionField::Assignee => $task['assignee_id'] === ($value === null ? null : (int) $value),
        };
    }

    /**
     * A priority counts as set unless it is "none"; every task is in some column.
     *
     * @param  TaskFacts  $task
     */
    private static function present(ConditionField $field, array $task): bool
    {
        return match ($field) {
            ConditionField::Priority => $task['priority'] !== Priority::None->value,
            ConditionField::Label => $task['label_ids'] !== [],
            ConditionField::Column => true,
            ConditionField::Assignee => $task['assignee_id'] !== null,
        };
    }
}
