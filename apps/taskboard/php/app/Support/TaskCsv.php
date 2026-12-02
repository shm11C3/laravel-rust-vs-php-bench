<?php

namespace App\Support;

use Carbon\CarbonInterface;

/**
 * The task export format: a header line, then one line per task. Fields are quoted only
 * when they contain a comma, a double quote or a line break; lines end with "\n".
 *
 * @phpstan-type ExportedTask array{
 *     key: string,
 *     title: string,
 *     column: string,
 *     priority: string,
 *     assignee: string|null,
 *     due_on: string|null,
 *     estimate_minutes: int|null,
 *     completed_at: CarbonInterface|null,
 *     labels: list<string>,
 * }
 */
final class TaskCsv
{
    public const HEADER = ['key', 'title', 'column', 'priority', 'assignee', 'due_on', 'estimate_minutes', 'completed_at', 'labels'];

    /**
     * Missing values become empty fields, completed_at is written in UTC to the second and
     * labels are joined with ";".
     *
     * @param  ExportedTask  $task
     * @return list<string>
     */
    public static function row(array $task): array
    {
        return [
            $task['key'],
            $task['title'],
            $task['column'],
            $task['priority'],
            $task['assignee'] ?? '',
            $task['due_on'] ?? '',
            (string) $task['estimate_minutes'],
            $task['completed_at']?->toIso8601ZuluString() ?? '',
            implode(';', $task['labels']),
        ];
    }

    /**
     * @param  iterable<ExportedTask>  $tasks
     */
    public static function document(iterable $tasks): string
    {
        $csv = self::line(self::HEADER);

        foreach ($tasks as $task) {
            $csv .= self::line(self::row($task));
        }

        return $csv;
    }

    /**
     * @param  list<string>  $fields
     */
    public static function line(array $fields): string
    {
        return implode(',', array_map(self::field(...), $fields))."\n";
    }

    private static function field(string $value): string
    {
        return preg_match('/[",\r\n]/', $value) === 1 ? '"'.str_replace('"', '""', $value).'"' : $value;
    }
}
