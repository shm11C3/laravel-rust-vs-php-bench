<?php

namespace Tests\Unit;

use App\Enums\Priority;
use App\Support\TaskImport;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class TaskImportTest extends TestCase
{
    private const ASSIGNEES = ['ada@example.com' => 7];

    #[Test]
    public function it_reads_columns_by_name_in_any_order(): void
    {
        $csv = "labels,Title,ignored,priority,assignee_email,due_on,estimate_minutes,description\n"
            ."bug; ui ;bug,Fix login,whatever,HIGH,Ada@Example.com,2026-12-24,90,Users can't sign in\n";

        $this->assertSame([
            'rows' => [[
                'line' => 2,
                'attributes' => [
                    'title' => 'Fix login',
                    'description' => "Users can't sign in",
                    'priority' => Priority::High,
                    'assignee_id' => 7,
                    'due_on' => '2026-12-24',
                    'estimate_minutes' => 90,
                ],
                'labels' => ['bug', 'ui'],
            ]],
            'errors' => [],
        ], TaskImport::parse($csv, self::ASSIGNEES));
    }

    #[Test]
    public function only_the_title_is_required(): void
    {
        $result = TaskImport::parse("title\n  Write docs  \n", self::ASSIGNEES);

        $this->assertSame([
            'title' => 'Write docs',
            'description' => null,
            'priority' => Priority::None,
            'assignee_id' => null,
            'due_on' => null,
            'estimate_minutes' => null,
        ], $result['rows'][0]['attributes']);
        $this->assertSame([], $result['rows'][0]['labels']);
    }

    #[Test]
    public function quoted_fields_may_hold_commas_quotes_and_line_breaks(): void
    {
        $csv = "\u{FEFF}title,description\r\n\"Ship, then celebrate\",\"Say \"\"done\"\"\nand go home\"\r\nNext,\r\n";

        $result = TaskImport::parse($csv, []);

        $this->assertSame('Ship, then celebrate', $result['rows'][0]['attributes']['title']);
        $this->assertSame("Say \"done\"\nand go home", $result['rows'][0]['attributes']['description']);
        $this->assertSame(['line' => 3, 'title' => 'Next'], ['line' => $result['rows'][1]['line'], 'title' => $result['rows'][1]['attributes']['title']]);
    }

    #[Test]
    public function every_problem_of_an_invalid_row_is_reported_with_its_line(): void
    {
        $csv = "title,priority,assignee_email,due_on,estimate_minutes,labels,description\n"
            ."Good,,,,,,\n"
            .',urgentish,bob@example.com,2026-02-30,0,'.str_repeat('x', 31).','.str_repeat('d', 20001)."\n"
            .str_repeat('t', 201).",low,,12/24/2026,1.5,,\n";

        $result = TaskImport::parse($csv, self::ASSIGNEES);

        $this->assertCount(1, $result['rows']);
        $this->assertSame([
            ['line' => 3, 'message' => 'The title is required.'],
            ['line' => 3, 'message' => 'The description may not be longer than 20000 characters.'],
            ['line' => 3, 'message' => 'The priority must be one of none, low, medium, high, urgent.'],
            ['line' => 3, 'message' => 'No one who can be assigned tasks has the email bob@example.com.'],
            ['line' => 3, 'message' => 'The due date must be a date in YYYY-MM-DD format.'],
            ['line' => 3, 'message' => 'The estimate must be a whole number of minutes between 1 and 100000.'],
            ['line' => 3, 'message' => 'Label names may not be longer than 30 characters.'],
            ['line' => 4, 'message' => 'The title may not be longer than 200 characters.'],
            ['line' => 4, 'message' => 'The due date must be a date in YYYY-MM-DD format.'],
            ['line' => 4, 'message' => 'The estimate must be a whole number of minutes between 1 and 100000.'],
        ], $result['errors']);
    }

    #[Test]
    public function blank_rows_are_skipped_but_still_counted(): void
    {
        $result = TaskImport::parse("title,labels\n\n , \nThird\n", []);

        $this->assertSame([4], array_column($result['rows'], 'line'));
        $this->assertSame([], $result['errors']);
    }

    #[Test]
    public function short_rows_leave_missing_fields_empty(): void
    {
        $result = TaskImport::parse("title,priority,estimate_minutes\nOnly a title\n", []);

        $this->assertSame(Priority::None, $result['rows'][0]['attributes']['priority']);
        $this->assertNull($result['rows'][0]['attributes']['estimate_minutes']);
    }

    #[Test]
    public function a_file_without_a_title_column_imports_nothing(): void
    {
        $this->assertSame(
            ['rows' => [], 'errors' => [['line' => 1, 'message' => 'The title column is missing.']]],
            TaskImport::parse("name,priority\nFix login,high\n", []),
        );
    }

    #[Test]
    public function an_empty_file_imports_nothing(): void
    {
        $this->assertSame(
            ['rows' => [], 'errors' => [['line' => 1, 'message' => 'The file is empty.']]],
            TaskImport::parse('', []),
        );
    }

    #[Test]
    public function the_first_column_with_a_name_wins(): void
    {
        $result = TaskImport::parse("title,TITLE\nFirst,Second\n", []);

        $this->assertSame('First', $result['rows'][0]['attributes']['title']);
    }
}
