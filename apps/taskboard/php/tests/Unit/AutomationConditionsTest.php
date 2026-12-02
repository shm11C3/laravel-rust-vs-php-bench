<?php

namespace Tests\Unit;

use App\Support\AutomationConditions;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class AutomationConditionsTest extends TestCase
{
    private const TASK = ['priority' => 'high', 'label_ids' => [3, 7], 'column_id' => 10, 'assignee_id' => 5];

    private const UNASSIGNED = ['priority' => 'none', 'label_ids' => [], 'column_id' => 10, 'assignee_id' => null];

    /**
     * @return array<string, array{array{priority: string, label_ids: list<int>, column_id: int, assignee_id: int|null}, string, string, int|string|null, bool}>
     */
    public static function conditions(): array
    {
        return [
            'priority is' => [self::TASK, 'priority', 'is', 'high', true],
            'priority is another' => [self::TASK, 'priority', 'is', 'low', false],
            'priority is not' => [self::TASK, 'priority', 'is_not', 'low', true],
            'priority is set' => [self::TASK, 'priority', 'is_set', null, true],
            'priority none is not set' => [self::UNASSIGNED, 'priority', 'is_not_set', null, true],
            'label is attached' => [self::TASK, 'label', 'is', 7, true],
            'label is not attached' => [self::TASK, 'label', 'is', 4, false],
            'label is not' => [self::TASK, 'label', 'is_not', 4, true],
            'label given as a string' => [self::TASK, 'label', 'is', '3', true],
            'some label is set' => [self::TASK, 'label', 'is_set', null, true],
            'no label is set' => [self::UNASSIGNED, 'label', 'is_set', null, false],
            'no label is not set' => [self::UNASSIGNED, 'label', 'is_not_set', null, true],
            'column is' => [self::TASK, 'column', 'is', 10, true],
            'column is not' => [self::TASK, 'column', 'is_not', 10, false],
            'column is always set' => [self::UNASSIGNED, 'column', 'is_set', null, true],
            'assignee is' => [self::TASK, 'assignee', 'is', 5, true],
            'assignee is someone else' => [self::TASK, 'assignee', 'is', 6, false],
            'assignee is not' => [self::TASK, 'assignee', 'is_not', 6, true],
            'assignee is nobody' => [self::UNASSIGNED, 'assignee', 'is', null, true],
            'assigned task is not nobody' => [self::TASK, 'assignee', 'is_not', null, true],
            'assignee is set' => [self::TASK, 'assignee', 'is_set', null, true],
            'unassigned is not set' => [self::UNASSIGNED, 'assignee', 'is_not_set', null, true],
            'unassigned is set' => [self::UNASSIGNED, 'assignee', 'is_set', null, false],
        ];
    }

    /**
     * @param  array{priority: string, label_ids: list<int>, column_id: int, assignee_id: int|null}  $task
     */
    #[Test]
    #[DataProvider('conditions')]
    public function it_evaluates_a_single_condition(array $task, string $field, string $operator, int|string|null $value, bool $expected): void
    {
        $this->assertSame($expected, AutomationConditions::match([['field' => $field, 'operator' => $operator, 'value' => $value]], $task));
    }

    #[Test]
    public function a_rule_without_conditions_always_matches(): void
    {
        $this->assertTrue(AutomationConditions::match([], self::TASK));
    }

    #[Test]
    public function every_condition_must_hold(): void
    {
        $priority = ['field' => 'priority', 'operator' => 'is', 'value' => 'high'];
        $label = ['field' => 'label', 'operator' => 'is', 'value' => 3];
        $unassigned = ['field' => 'assignee', 'operator' => 'is_not_set', 'value' => null];

        $this->assertTrue(AutomationConditions::match([$priority, $label], self::TASK));
        $this->assertFalse(AutomationConditions::match([$priority, $label, $unassigned], self::TASK));
    }

    #[Test]
    public function a_missing_value_reads_as_null(): void
    {
        $this->assertTrue(AutomationConditions::match([['field' => 'assignee', 'operator' => 'is']], self::UNASSIGNED));
    }
}
