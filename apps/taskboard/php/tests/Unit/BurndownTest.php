<?php

namespace Tests\Unit;

use App\Support\Burndown;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class BurndownTest extends TestCase
{
    #[Test]
    public function it_counts_open_tasks_at_the_end_of_each_day(): void
    {
        $tasks = [
            ['created_on' => '2026-12-01', 'completed_on' => '2026-12-02'],
            ['created_on' => '2026-12-01', 'completed_on' => null],
            ['created_on' => '2026-12-03', 'completed_on' => '2026-12-03'],
            ['created_on' => '2026-12-02', 'completed_on' => '2026-12-04'],
        ];

        $this->assertSame([
            ['date' => '2026-12-01', 'remaining' => 2],
            ['date' => '2026-12-02', 'remaining' => 2],
            ['date' => '2026-12-03', 'remaining' => 2],
            ['date' => '2026-12-04', 'remaining' => 1],
        ], Burndown::series('2026-12-01', '2026-12-10', '2026-12-04', $tasks));
    }

    #[Test]
    public function the_period_ends_on_the_due_date_when_it_has_passed(): void
    {
        $series = Burndown::series('2026-11-28', '2026-11-30', '2026-12-04', []);

        $this->assertSame(['2026-11-28', '2026-11-29', '2026-11-30'], array_column($series, 'date'));
        $this->assertSame([0, 0, 0], array_column($series, 'remaining'));
    }

    #[Test]
    public function without_a_start_date_it_starts_when_the_first_task_was_created(): void
    {
        $tasks = [
            ['created_on' => '2026-12-03', 'completed_on' => null],
            ['created_on' => '2026-12-02', 'completed_on' => null],
        ];

        $this->assertSame([
            ['date' => '2026-12-02', 'remaining' => 1],
            ['date' => '2026-12-03', 'remaining' => 2],
        ], Burndown::series(null, null, '2026-12-03', $tasks));
    }

    #[Test]
    public function without_a_start_date_or_tasks_it_is_just_today(): void
    {
        $this->assertSame([['date' => '2026-12-04', 'remaining' => 0]], Burndown::series(null, null, '2026-12-04', []));
    }

    #[Test]
    public function a_reversed_period_is_empty(): void
    {
        $this->assertSame([], Burndown::series('2026-12-10', null, '2026-12-04', []));
        $this->assertSame([], Burndown::series('2026-12-03', '2026-12-01', '2026-12-04', []));
    }

    #[Test]
    public function a_task_completed_on_a_day_no_longer_counts_that_day(): void
    {
        $tasks = [['created_on' => '2026-12-01', 'completed_on' => '2026-12-01']];

        $this->assertSame(0, Burndown::remainingOn('2026-12-01', $tasks));
        $this->assertSame(0, Burndown::remainingOn('2026-11-30', $tasks));
    }
}
