<?php

namespace Tests\Unit;

use App\Support\TimeReport;
use Carbon\CarbonImmutable;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class TimeReportTest extends TestCase
{
    /**
     * @return array<string, array{int, string}>
     */
    public static function durations(): array
    {
        return [
            'nothing' => [0, '0h 0m'],
            'minutes only' => [45, '0h 45m'],
            'whole hours' => [120, '2h 0m'],
            'hours and minutes' => [750, '12h 30m'],
            'more than a day' => [1505, '25h 5m'],
        ];
    }

    #[Test]
    #[DataProvider('durations')]
    public function it_formats_minutes_as_hours_and_minutes(int $minutes, string $formatted): void
    {
        $this->assertSame($formatted, TimeReport::format($minutes));
    }

    /**
     * @return array<string, array{string, string}>
     */
    public static function weekStarts(): array
    {
        return [
            'monday' => ['2026-11-30', '2026-11-30'],
            'wednesday' => ['2026-12-02', '2026-11-30'],
            'sunday' => ['2026-12-06', '2026-11-30'],
            'across a year boundary' => ['2027-01-01', '2026-12-28'],
        ];
    }

    #[Test]
    #[DataProvider('weekStarts')]
    public function weeks_start_on_monday(string $date, string $monday): void
    {
        $this->assertSame($monday, TimeReport::weekStart(CarbonImmutable::parse($date))->toDateString());
    }

    #[Test]
    public function it_lists_every_week_overlapping_the_period(): void
    {
        $this->assertSame(
            ['2026-11-23', '2026-11-30', '2026-12-07'],
            TimeReport::weeks(CarbonImmutable::parse('2026-11-29'), CarbonImmutable::parse('2026-12-07')),
        );
        $this->assertSame(['2026-11-30'], TimeReport::weeks(CarbonImmutable::parse('2026-12-02'), CarbonImmutable::parse('2026-12-02')));
    }

    #[Test]
    public function it_totals_by_user_with_the_most_time_first(): void
    {
        $report = new TimeReport([
            $this->entry(user: 2, minutes: 30),
            $this->entry(user: 1, minutes: 45),
            $this->entry(user: 2, minutes: 60),
            $this->entry(user: 3, minutes: 45),
        ]);

        $this->assertSame(180, $report->total());
        $this->assertSame([
            ['id' => 2, 'minutes' => 90],
            ['id' => 1, 'minutes' => 45],
            ['id' => 3, 'minutes' => 45],
        ], $report->byUser());
    }

    #[Test]
    public function time_counts_toward_every_label_and_unlabelled_time_is_grouped(): void
    {
        $report = new TimeReport([
            $this->entry(labels: [4, 9], minutes: 60),
            $this->entry(labels: [9], minutes: 30),
            $this->entry(labels: [], minutes: 20),
            $this->entry(labels: [], minutes: 40),
        ]);

        $this->assertSame(150, $report->total());
        $this->assertSame([
            ['id' => 9, 'minutes' => 90],
            ['id' => 4, 'minutes' => 60],
            ['id' => null, 'minutes' => 60],
        ], $report->byLabel());
    }

    #[Test]
    public function unlabelled_time_has_no_row_when_every_task_is_labelled(): void
    {
        $this->assertSame([['id' => 1, 'minutes' => 10]], (new TimeReport([$this->entry(labels: [1], minutes: 10)]))->byLabel());
        $this->assertSame([], (new TimeReport([]))->byLabel());
    }

    #[Test]
    public function it_buckets_time_into_weeks_including_empty_ones(): void
    {
        $report = new TimeReport([
            $this->entry(on: '2026-11-16', minutes: 15),
            $this->entry(on: '2026-11-22', minutes: 30),
            $this->entry(on: '2026-12-07', minutes: 60),
        ]);

        $this->assertSame([
            '2026-11-16' => 45,
            '2026-11-23' => 0,
            '2026-11-30' => 0,
            '2026-12-07' => 60,
        ], $report->byWeek(CarbonImmutable::parse('2026-11-16'), CarbonImmutable::parse('2026-12-07')));
    }

    /**
     * @param  list<int>  $labels
     * @return array{user_id: int, label_ids: list<int>, spent_on: string, minutes: int}
     */
    private function entry(int $user = 1, array $labels = [], string $on = '2026-12-01', int $minutes = 30): array
    {
        return ['user_id' => $user, 'label_ids' => $labels, 'spent_on' => $on, 'minutes' => $minutes];
    }
}
