<?php

namespace App\Support;

use App\Enums\Priority;

/**
 * Reads and validates a task import CSV. The first record is the header; columns are matched
 * by name (trimmed, case-insensitive) in any order and unknown columns are ignored. Line
 * numbers count CSV records, the header being line 1. Every value is trimmed, and blank rows
 * are skipped.
 *
 * @phpstan-type ImportedRow array{
 *     line: int,
 *     attributes: array{
 *         title: string,
 *         description: string|null,
 *         priority: Priority,
 *         assignee_id: int|null,
 *         due_on: string|null,
 *         estimate_minutes: int|null,
 *     },
 *     labels: list<string>,
 * }
 * @phpstan-type ImportError array{line: int, message: string}
 */
final class TaskImport
{
    public const COLUMNS = ['title', 'description', 'priority', 'assignee_email', 'due_on', 'estimate_minutes', 'labels'];

    public const DEFAULT_LABEL_COLOR = '#64748B';

    /**
     * Valid rows become tasks; every problem with an invalid row is reported on its own,
     * in column order.
     *
     * @param  array<string, int>  $assignees  user ids of the people tasks can be assigned to, by lowercase email
     * @return array{rows: list<ImportedRow>, errors: list<ImportError>}
     */
    public static function parse(string $csv, array $assignees): array
    {
        $records = self::records($csv);
        $header = array_shift($records);

        if ($header === null) {
            return ['rows' => [], 'errors' => [['line' => 1, 'message' => 'The file is empty.']]];
        }

        $columns = self::columns($header);

        if (! isset($columns['title'])) {
            return ['rows' => [], 'errors' => [['line' => 1, 'message' => 'The title column is missing.']]];
        }

        $rows = [];
        $errors = [];

        foreach ($records as $index => $record) {
            if (trim(implode('', $record)) === '') {
                continue;
            }

            $line = $index + 2;
            $values = [];
            foreach (self::COLUMNS as $column) {
                $values[$column] = isset($columns[$column]) ? trim($record[$columns[$column]] ?? '') : '';
            }

            ['errors' => $messages, 'attributes' => $attributes, 'labels' => $labels] = self::row($values, $assignees);

            foreach ($messages as $message) {
                $errors[] = ['line' => $line, 'message' => $message];
            }

            if ($messages === []) {
                $rows[] = ['line' => $line, 'attributes' => $attributes, 'labels' => $labels];
            }
        }

        return ['rows' => $rows, 'errors' => $errors];
    }

    /**
     * Splits RFC 4180 CSV (quoted fields may hold commas, quotes doubled, line breaks) into records.
     *
     * @return list<list<string>>
     */
    public static function records(string $csv): array
    {
        $stream = fopen('php://temp', 'r+');
        fwrite($stream, preg_replace('/^\xEF\xBB\xBF/', '', $csv));
        rewind($stream);

        $records = [];
        while (($record = fgetcsv($stream, escape: '')) !== false) {
            $records[] = array_map(fn (?string $field) => (string) $field, $record);
        }

        fclose($stream);

        return $records;
    }

    /**
     * @param  list<string>  $header
     * @return array<string, int> column index by known column name (first occurrence wins)
     */
    private static function columns(array $header): array
    {
        $columns = [];

        foreach ($header as $index => $name) {
            $name = mb_strtolower(trim($name));

            if (in_array($name, self::COLUMNS, true) && ! isset($columns[$name])) {
                $columns[$name] = $index;
            }
        }

        return $columns;
    }

    /**
     * @param  array<string, string>  $values  trimmed values by column name
     * @param  array<string, int>  $assignees
     * @return array{errors: list<string>, attributes: ImportedRow['attributes'], labels: list<string>}
     */
    private static function row(array $values, array $assignees): array
    {
        $errors = [];

        $title = $values['title'];
        if ($title === '') {
            $errors[] = 'The title is required.';
        } elseif (mb_strlen($title) > 200) {
            $errors[] = 'The title may not be longer than 200 characters.';
        }

        $description = $values['description'] === '' ? null : $values['description'];
        if ($description !== null && mb_strlen($description) > 20000) {
            $errors[] = 'The description may not be longer than 20000 characters.';
        }

        $priority = $values['priority'] === '' ? Priority::None : Priority::tryFrom(mb_strtolower($values['priority']));
        if ($priority === null) {
            $errors[] = 'The priority must be one of none, low, medium, high, urgent.';
        }

        $email = mb_strtolower($values['assignee_email']);
        $assigneeId = $email === '' ? null : ($assignees[$email] ?? null);
        if ($email !== '' && $assigneeId === null) {
            $errors[] = "No one who can be assigned tasks has the email {$values['assignee_email']}.";
        }

        $dueOn = $values['due_on'] === '' ? null : $values['due_on'];
        if ($dueOn !== null && ! self::isDate($dueOn)) {
            $errors[] = 'The due date must be a date in YYYY-MM-DD format.';
        }

        $estimate = $values['estimate_minutes'] === '' ? null : $values['estimate_minutes'];
        if ($estimate !== null && (! ctype_digit($estimate) || (int) $estimate < 1 || (int) $estimate > 100000)) {
            $errors[] = 'The estimate must be a whole number of minutes between 1 and 100000.';
        }

        $labels = self::labels($values['labels']);
        if (array_filter($labels, fn (string $name) => mb_strlen($name) > 30) !== []) {
            $errors[] = 'Label names may not be longer than 30 characters.';
        }

        return [
            'errors' => $errors,
            'attributes' => [
                'title' => $title,
                'description' => $description,
                'priority' => $priority ?? Priority::None,
                'assignee_id' => $assigneeId,
                'due_on' => $dueOn,
                'estimate_minutes' => $estimate === null ? null : (int) $estimate,
            ],
            'labels' => $labels,
        ];
    }

    /**
     * Label names separated by ";", trimmed, without blanks or repeats.
     *
     * @return list<string>
     */
    private static function labels(string $value): array
    {
        $names = array_filter(array_map(trim(...), explode(';', $value)), fn (string $name) => $name !== '');

        return array_values(array_unique($names));
    }

    private static function isDate(string $value): bool
    {
        return preg_match('/^(\d{4})-(\d{2})-(\d{2})$/', $value, $parts) === 1
            && checkdate((int) $parts[2], (int) $parts[3], (int) $parts[1]);
    }
}
