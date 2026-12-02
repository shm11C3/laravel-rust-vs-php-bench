<?php

namespace Tests\Unit;

use App\Support\Workload;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class WorkloadTest extends TestCase
{
    #[Test]
    public function rows_count_open_overdue_and_estimated_work_per_member(): void
    {
        $members = [
            ['id' => 1, 'name' => 'Ada', 'today' => '2026-12-02'],
            ['id' => 2, 'name' => 'Bob', 'today' => '2026-12-03'],
        ];
        $tasks = [
            ['assignee_id' => 1, 'project_id' => 10, 'due_on' => '2026-12-01', 'estimate_minutes' => 30],
            ['assignee_id' => 1, 'project_id' => 20, 'due_on' => '2026-12-02', 'estimate_minutes' => null],
            ['assignee_id' => 1, 'project_id' => 20, 'due_on' => null, 'estimate_minutes' => 45],
            ['assignee_id' => 2, 'project_id' => 10, 'due_on' => '2026-12-02', 'estimate_minutes' => 60],
            ['assignee_id' => null, 'project_id' => 10, 'due_on' => '2026-12-01', 'estimate_minutes' => 15],
            ['assignee_id' => 9, 'project_id' => 10, 'due_on' => null, 'estimate_minutes' => 15],
        ];

        $this->assertSame([
            [
                'user_id' => 1,
                'open_tasks' => 3,
                'overdue_tasks' => 1,
                'estimate_minutes' => 75,
                'projects' => [['id' => 20, 'open_tasks' => 2], ['id' => 10, 'open_tasks' => 1]],
            ],
            [
                'user_id' => 2,
                'open_tasks' => 1,
                'overdue_tasks' => 1,
                'estimate_minutes' => 60,
                'projects' => [['id' => 10, 'open_tasks' => 1]],
            ],
        ], Workload::rows($members, $tasks, [10 => 'Website', 20 => 'API']));
    }

    #[Test]
    public function idle_members_get_an_empty_row_and_ties_go_by_name(): void
    {
        $members = [
            ['id' => 1, 'name' => 'Zoe', 'today' => '2026-12-02'],
            ['id' => 2, 'name' => 'Ada', 'today' => '2026-12-02'],
            ['id' => 3, 'name' => 'Max', 'today' => '2026-12-02'],
        ];
        $tasks = [
            ['assignee_id' => 1, 'project_id' => 10, 'due_on' => null, 'estimate_minutes' => null],
            ['assignee_id' => 2, 'project_id' => 10, 'due_on' => null, 'estimate_minutes' => null],
        ];

        $rows = Workload::rows($members, $tasks, [10 => 'Website']);

        $this->assertSame([2, 1, 3], array_column($rows, 'user_id'));
        $this->assertSame(
            ['user_id' => 3, 'open_tasks' => 0, 'overdue_tasks' => 0, 'estimate_minutes' => 0, 'projects' => []],
            $rows[2],
        );
    }

    #[Test]
    public function unassigned_tasks_are_counted_against_the_given_day(): void
    {
        $tasks = [
            ['assignee_id' => null, 'project_id' => 10, 'due_on' => '2026-12-01', 'estimate_minutes' => null],
            ['assignee_id' => null, 'project_id' => 10, 'due_on' => '2026-12-02', 'estimate_minutes' => null],
            ['assignee_id' => null, 'project_id' => 10, 'due_on' => null, 'estimate_minutes' => null],
            ['assignee_id' => 1, 'project_id' => 10, 'due_on' => '2026-11-01', 'estimate_minutes' => null],
        ];

        $this->assertSame(['open_tasks' => 3, 'overdue_tasks' => 1], Workload::unassigned($tasks, '2026-12-02'));
        $this->assertSame(['open_tasks' => 0, 'overdue_tasks' => 0], Workload::unassigned([], '2026-12-02'));
    }
}
