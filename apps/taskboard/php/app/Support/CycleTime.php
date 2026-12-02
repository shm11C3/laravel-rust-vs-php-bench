<?php

namespace App\Support;

use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;

/**
 * Hours from creation to completion of completed tasks, summarised overall and per Monday-based
 * week (by completion date in UTC). Each task's hours are rounded to one decimal first; the
 * statistics are computed from those and also rounded to one decimal.
 *
 * @phpstan-type Completion array{completed_on: string, hours: float}
 * @phpstan-type Summary array{completed: int, average_hours: float|null, median_hours: float|null, p90_hours: float|null}
 */
final class CycleTime
{
    public static function hours(CarbonInterface $createdAt, CarbonInterface $completedAt): float
    {
        return round($createdAt->diffInSeconds($completedAt) / 3600, 1);
    }

    /**
     * The median and the 90th percentile use the nearest-rank method. Without any tasks every
     * statistic is null.
     *
     * @param  list<float>  $hours
     * @return Summary
     */
    public static function summarize(array $hours): array
    {
        if ($hours === []) {
            return ['completed' => 0, 'average_hours' => null, 'median_hours' => null, 'p90_hours' => null];
        }

        sort($hours);

        return [
            'completed' => count($hours),
            'average_hours' => round(array_sum($hours) / count($hours), 1),
            'median_hours' => self::nearestRank($hours, 50),
            'p90_hours' => self::nearestRank($hours, 90),
        ];
    }

    /**
     * The value at rank ceil(percentile / 100 × n) of the sorted values.
     *
     * @param  non-empty-list<float>  $sorted
     */
    public static function nearestRank(array $sorted, int $percentile): float
    {
        $rank = intdiv($percentile * count($sorted) + 99, 100);

        return $sorted[max($rank, 1) - 1];
    }

    /**
     * Every week overlapping the period, including empty ones, in date order. Completions outside
     * the period are ignored.
     *
     * @param  list<Completion>  $completions
     * @return array<string, Summary> week start (Y-m-d) => summary
     */
    public static function byWeek(array $completions, CarbonImmutable $from, CarbonImmutable $to): array
    {
        $hoursByWeek = array_fill_keys(TimeReport::weeks($from, $to), []);

        foreach ($completions as $completion) {
            $day = CarbonImmutable::parse($completion['completed_on']);

            if ($day->betweenIncluded($from, $to)) {
                $hoursByWeek[TimeReport::weekStart($day)->toDateString()][] = $completion['hours'];
            }
        }

        return array_map(self::summarize(...), $hoursByWeek);
    }
}
