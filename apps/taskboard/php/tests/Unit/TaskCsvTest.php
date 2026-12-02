<?php

namespace Tests\Unit;

use App\Support\TaskCsv;
use Carbon\CarbonImmutable;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class TaskCsvTest extends TestCase
{
    #[Test]
    public function it_builds_a_row_from_a_task(): void
    {
        $this->assertSame(
            ['WEB-12', 'Fix login', 'In Progress', 'high', 'Ada', '2026-12-24', '90', '2026-12-02T03:55:08Z', 'bug;frontend'],
            TaskCsv::row($this->task([
                'completed_at' => CarbonImmutable::parse('2026-12-02 12:55:08', 'Asia/Tokyo'),
                'labels' => ['bug', 'frontend'],
            ])),
        );
    }

    #[Test]
    public function missing_values_become_empty_fields(): void
    {
        $this->assertSame(
            ['WEB-12', 'Fix login', 'In Progress', 'high', '', '', '', '', ''],
            TaskCsv::row($this->task(['assignee' => null, 'due_on' => null, 'estimate_minutes' => null])),
        );
    }

    #[Test]
    public function fields_are_quoted_only_when_needed(): void
    {
        $this->assertSame(
            "plain,\"a, b\",\"say \"\"hi\"\"\",\"two\nlines\",spaced out\n",
            TaskCsv::line(['plain', 'a, b', 'say "hi"', "two\nlines", 'spaced out']),
        );
    }

    #[Test]
    public function the_document_starts_with_a_header(): void
    {
        $this->assertSame(
            "key,title,column,priority,assignee,due_on,estimate_minutes,completed_at,labels\n"
            ."WEB-12,Fix login,In Progress,high,Ada,2026-12-24,90,,\n",
            TaskCsv::document([$this->task()]),
        );
        $this->assertSame("key,title,column,priority,assignee,due_on,estimate_minutes,completed_at,labels\n", TaskCsv::document([]));
    }

    /**
     * @param  array<string, mixed>  $overrides
     * @return array{key: string, title: string, column: string, priority: string, assignee: string|null, due_on: string|null, estimate_minutes: int|null, completed_at: CarbonImmutable|null, labels: list<string>}
     */
    private function task(array $overrides = []): array
    {
        return [
            'key' => 'WEB-12',
            'title' => 'Fix login',
            'column' => 'In Progress',
            'priority' => 'high',
            'assignee' => 'Ada',
            'due_on' => '2026-12-24',
            'estimate_minutes' => 90,
            'completed_at' => null,
            'labels' => [],
            ...$overrides,
        ];
    }
}
