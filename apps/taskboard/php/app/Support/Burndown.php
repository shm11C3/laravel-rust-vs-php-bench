<?php

namespace App\Support;

use Carbon\CarbonImmutable;

/**
 * The open-task count of a milestone at the end of each day. Dates are `YYYY-MM-DD` strings
 * already converted to the viewer's timezone.
 *
 * @phpstan-type BurndownTask array{created_on: string, completed_on: string|null}
 */
final class Burndown
{
    /**
     * The period runs from the start date (or the day the first task was created, or today)
     * to the due date or today, whichever comes first. A reversed period has no points.
     *
     * @param  list<BurndownTask>  $tasks
     * @return list<array{date: string, remaining: int}>
     */
    public static function series(?string $startsOn, ?string $dueOn, string $today, array $tasks): array
    {
        $from = CarbonImmutable::parse($startsOn ?? self::firstCreatedOn($tasks) ?? $today);
        $to = CarbonImmutable::parse($dueOn === null ? $today : min($dueOn, $today));

        $points = [];

        for ($day = $from; $day->lessThanOrEqualTo($to); $day = $day->addDay()) {
            $points[] = ['date' => $day->toDateString(), 'remaining' => self::remainingOn($day->toDateString(), $tasks)];
        }

        return $points;
    }

    /**
     * Tasks created by the end of the day that weren't completed by then.
     *
     * @param  list<BurndownTask>  $tasks
     */
    public static function remainingOn(string $date, array $tasks): int
    {
        return count(array_filter(
            $tasks,
            fn (array $task) => $task['created_on'] <= $date && ($task['completed_on'] === null || $task['completed_on'] > $date),
        ));
    }

    /**
     * @param  list<BurndownTask>  $tasks
     */
    private static function firstCreatedOn(array $tasks): ?string
    {
        return $tasks === [] ? null : min(array_column($tasks, 'created_on'));
    }
}
