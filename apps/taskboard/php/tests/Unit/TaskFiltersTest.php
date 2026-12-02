<?php

namespace Tests\Unit;

use App\Support\TaskFilters;
use Carbon\CarbonImmutable;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class TaskFiltersTest extends TestCase
{
    #[Test]
    public function nothing_is_echoed_when_nothing_was_given(): void
    {
        $this->assertSame([], TaskFilters::fromInput([])->toArray());
    }

    #[Test]
    public function valid_values_are_kept_as_strings(): void
    {
        $filters = TaskFilters::fromInput([
            'assignee' => 'me',
            'label' => 3,
            'priority' => 'urgent',
            'due' => 'week',
            'q' => '  login bug ',
            'status' => 'all',
            'page' => '2',
        ]);

        $this->assertSame([
            'assignee' => 'me',
            'label' => '3',
            'priority' => 'urgent',
            'due' => 'week',
            'q' => 'login bug',
            'status' => 'all',
        ], $filters->toArray());
    }

    #[Test]
    public function invalid_values_are_dropped(): void
    {
        $filters = TaskFilters::fromInput([
            'assignee' => 'someone',
            'label' => 'bug',
            'priority' => 'critical',
            'due' => 'tomorrow',
            'q' => '   ',
            'status' => 'archived',
            'extra' => 'x',
        ]);

        $this->assertSame([], $filters->toArray());
    }

    #[Test]
    public function array_values_are_ignored(): void
    {
        $this->assertSame([], TaskFilters::fromInput(['assignee' => ['1', '2']])->toArray());
    }

    #[Test]
    public function assignee_accepts_ids_and_none(): void
    {
        $this->assertSame('42', TaskFilters::fromInput(['assignee' => '42'])->toArray()['assignee']);
        $this->assertSame('none', TaskFilters::fromInput(['assignee' => 'none'])->toArray()['assignee']);
    }

    #[Test]
    public function custom_field_filters_are_echoed_as_flat_keys_in_id_order(): void
    {
        $filters = TaskFilters::fromInput([
            'status' => 'all',
            'cf' => ['12' => ' Acme ', '3' => 'M', 'x' => 'y', '4' => '', '5' => ['nested']],
        ]);

        $this->assertSame(['status' => 'all', 'cf.3' => 'M', 'cf.12' => 'Acme'], $filters->toArray());
    }

    #[Test]
    public function custom_field_filters_must_be_a_map(): void
    {
        $this->assertSame([], TaskFilters::fromInput(['cf' => 'Acme'])->toArray());
    }

    #[Test]
    public function saved_filters_may_use_the_list_keys_and_custom_field_keys(): void
    {
        $this->assertTrue(TaskFilters::isKey('assignee'));
        $this->assertTrue(TaskFilters::isKey('cf.12'));
        $this->assertFalse(TaskFilters::isKey('cf.'));
        $this->assertFalse(TaskFilters::isKey('cf.x'));
        $this->assertFalse(TaskFilters::isKey('page'));
    }

    /**
     * @return array<string, array{string, string}>
     */
    public static function weeks(): array
    {
        return [
            'monday' => ['2026-11-30', '2026-12-06'],
            'wednesday' => ['2026-12-02', '2026-12-06'],
            'sunday' => ['2026-12-06', '2026-12-06'],
        ];
    }

    #[Test]
    #[DataProvider('weeks')]
    public function the_week_ends_on_sunday(string $today, string $sunday): void
    {
        $this->assertSame($sunday, TaskFilters::endOfWeek(CarbonImmutable::parse($today))->toDateString());
    }
}
