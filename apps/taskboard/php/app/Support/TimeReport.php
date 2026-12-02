<?php

namespace App\Support;

use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;

/**
 * Totals logged minutes overall, per user, per label and per Monday-based week.
 *
 * @phpstan-type Entry array{user_id: int, label_ids: list<int>, spent_on: string, minutes: int}
 * @phpstan-type Total array{id: int|null, minutes: int}
 */
final class TimeReport
{
    /**
     * @param  list<Entry>  $entries
     */
    public function __construct(private readonly array $entries) {}

    public function total(): int
    {
        return array_sum(array_column($this->entries, 'minutes'));
    }

    /**
     * @return list<Total> most minutes first
     */
    public function byUser(): array
    {
        $totals = [];
        foreach ($this->entries as $entry) {
            $totals[$entry['user_id']] = ($totals[$entry['user_id']] ?? 0) + $entry['minutes'];
        }

        return self::ranked(array_map(
            fn (int $id, int $minutes) => ['id' => $id, 'minutes' => $minutes],
            array_keys($totals),
            $totals,
        ));
    }

    /**
     * Time on a task with several labels counts toward each of them; time on unlabelled tasks
     * is totalled under a null id.
     *
     * @return list<Total> most minutes first
     */
    public function byLabel(): array
    {
        $totals = [];
        $unlabelled = null;
        foreach ($this->entries as $entry) {
            if ($entry['label_ids'] === []) {
                $unlabelled = ($unlabelled ?? 0) + $entry['minutes'];
            }

            foreach (array_unique($entry['label_ids']) as $labelId) {
                $totals[$labelId] = ($totals[$labelId] ?? 0) + $entry['minutes'];
            }
        }

        $rows = array_map(fn (int $id, int $minutes) => ['id' => $id, 'minutes' => $minutes], array_keys($totals), $totals);

        if ($unlabelled !== null) {
            $rows[] = ['id' => null, 'minutes' => $unlabelled];
        }

        return self::ranked($rows);
    }

    /**
     * Every week overlapping the period, including empty ones, in date order.
     *
     * @return array<string, int> week start (Y-m-d) => minutes
     */
    public function byWeek(CarbonImmutable $from, CarbonImmutable $to): array
    {
        $weeks = array_fill_keys(self::weeks($from, $to), 0);

        foreach ($this->entries as $entry) {
            $week = self::weekStart(CarbonImmutable::parse($entry['spent_on']))->toDateString();

            if (array_key_exists($week, $weeks)) {
                $weeks[$week] += $entry['minutes'];
            }
        }

        return $weeks;
    }

    public static function weekStart(CarbonImmutable $date): CarbonImmutable
    {
        return $date->startOfWeek(CarbonInterface::MONDAY)->startOfDay();
    }

    /**
     * @return list<string> the Mondays (Y-m-d) of the weeks overlapping the period
     */
    public static function weeks(CarbonImmutable $from, CarbonImmutable $to): array
    {
        $weeks = [];
        for ($week = self::weekStart($from); $week->lte($to); $week = $week->addWeek()) {
            $weeks[] = $week->toDateString();
        }

        return $weeks;
    }

    public static function format(int $minutes): string
    {
        return sprintf('%dh %dm', intdiv($minutes, 60), $minutes % 60);
    }

    /**
     * Sorts by minutes (descending), then by id with the null id last.
     *
     * @param  list<Total>  $rows
     * @return list<Total>
     */
    private static function ranked(array $rows): array
    {
        usort($rows, fn (array $a, array $b) => [$b['minutes'], $a['id'] === null, $a['id']]
            <=> [$a['minutes'], $b['id'] === null, $b['id']]);

        return $rows;
    }
}
