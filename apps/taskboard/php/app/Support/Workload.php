<?php

namespace App\Support;

/**
 * Open-task load per member. A task is overdue when its due date is before "today" for whoever
 * it is counted against: the assignee, or the viewer for unassigned tasks.
 *
 * @phpstan-type Member array{id: int, name: string, today: string}
 * @phpstan-type OpenTask array{assignee_id: int|null, project_id: int, due_on: string|null, estimate_minutes: int|null}
 * @phpstan-type Row array{user_id: int, open_tasks: int, overdue_tasks: int, estimate_minutes: int, projects: list<array{id: int, open_tasks: int}>}
 */
final class Workload
{
    /**
     * Every member gets a row, busiest first, then by name. A row's projects are those with
     * open tasks for the member, ordered by project name.
     *
     * @param  list<Member>  $members
     * @param  list<OpenTask>  $tasks
     * @param  array<int, string>  $projectNames  project id => name
     * @return list<Row>
     */
    public static function rows(array $members, array $tasks, array $projectNames): array
    {
        $tasksByAssignee = [];
        foreach ($tasks as $task) {
            if ($task['assignee_id'] !== null) {
                $tasksByAssignee[$task['assignee_id']][] = $task;
            }
        }

        $rows = array_map(function (array $member) use ($tasksByAssignee, $projectNames) {
            $tasks = $tasksByAssignee[$member['id']] ?? [];
            $perProject = array_count_values(array_column($tasks, 'project_id'));
            uksort($perProject, fn (int $a, int $b) => [$projectNames[$a] ?? '', $a] <=> [$projectNames[$b] ?? '', $b]);

            return [
                'user_id' => $member['id'],
                'name' => $member['name'],
                ...self::counts($tasks, $member['today']),
                'estimate_minutes' => array_sum(array_map(fn (array $task) => $task['estimate_minutes'] ?? 0, $tasks)),
                'projects' => array_map(
                    fn (int $id, int $count) => ['id' => $id, 'open_tasks' => $count],
                    array_keys($perProject),
                    $perProject,
                ),
            ];
        }, $members);

        usort($rows, fn (array $a, array $b) => [$b['open_tasks'], $a['name'], $a['user_id']]
            <=> [$a['open_tasks'], $b['name'], $b['user_id']]);

        return array_map(function (array $row) {
            unset($row['name']);

            return $row;
        }, $rows);
    }

    /**
     * @param  list<OpenTask>  $tasks
     * @return array{open_tasks: int, overdue_tasks: int}
     */
    public static function unassigned(array $tasks, string $today): array
    {
        return self::counts(array_values(array_filter($tasks, fn (array $task) => $task['assignee_id'] === null)), $today);
    }

    /**
     * @param  list<OpenTask>  $tasks
     * @return array{open_tasks: int, overdue_tasks: int}
     */
    private static function counts(array $tasks, string $today): array
    {
        return [
            'open_tasks' => count($tasks),
            'overdue_tasks' => count(array_filter($tasks, fn (array $task) => $task['due_on'] !== null && $task['due_on'] < $today)),
        ];
    }
}
