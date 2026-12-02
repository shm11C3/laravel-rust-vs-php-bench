<?php

namespace Tests\Unit;

use App\Support\CycleTime;
use Carbon\CarbonImmutable;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class CycleTimeTest extends TestCase
{
    #[Test]
    public function hours_are_rounded_to_one_decimal(): void
    {
        $created = CarbonImmutable::parse('2026-12-01 08:00:00');

        $this->assertSame(1.5, CycleTime::hours($created, $created->addMinutes(90)));
        $this->assertSame(0.1, CycleTime::hours($created, $created->addMinutes(3)));
        $this->assertSame(0.0, CycleTime::hours($created, $created->addMinutes(2)));
        $this->assertSame(48.0, CycleTime::hours($created, $created->addDays(2)));
    }

    /**
     * @return array<string, array{list<float>, int, float}>
     */
    public static function ranks(): array
    {
        return [
            'single value' => [[4.0], 90, 4.0],
            'median of an odd count' => [[1.0, 2.0, 3.0], 50, 2.0],
            'median of an even count takes the lower middle' => [[1.0, 2.0, 3.0, 4.0], 50, 2.0],
            'p90 of ten is the ninth' => [[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0], 90, 9.0],
            'p90 of eleven rounds the rank up' => [[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0], 90, 10.0],
            'p90 of two is the larger' => [[1.0, 2.0], 90, 2.0],
        ];
    }

    /**
     * @param  non-empty-list<float>  $sorted
     */
    #[Test]
    #[DataProvider('ranks')]
    public function percentiles_use_the_nearest_rank(array $sorted, int $percentile, float $expected): void
    {
        $this->assertSame($expected, CycleTime::nearestRank($sorted, $percentile));
    }

    #[Test]
    public function summaries_sort_before_ranking(): void
    {
        $this->assertSame(
            ['completed' => 4, 'average_hours' => 4.4, 'median_hours' => 2.5, 'p90_hours' => 10.0],
            CycleTime::summarize([10.0, 2.5, 1.0, 4.0]),
        );
    }

    #[Test]
    public function an_empty_summary_has_null_statistics(): void
    {
        $this->assertSame(
            ['completed' => 0, 'average_hours' => null, 'median_hours' => null, 'p90_hours' => null],
            CycleTime::summarize([]),
        );
    }

    #[Test]
    public function weeks_cover_the_period_including_empty_ones(): void
    {
        $weeks = CycleTime::byWeek([
            ['completed_on' => '2026-11-30', 'hours' => 2.0],
            ['completed_on' => '2026-12-06', 'hours' => 4.0],
            ['completed_on' => '2026-12-16', 'hours' => 1.0],
            ['completed_on' => '2026-11-27', 'hours' => 9.0],
        ], CarbonImmutable::parse('2026-11-28'), CarbonImmutable::parse('2026-12-16'));

        $this->assertSame(['2026-11-23', '2026-11-30', '2026-12-07', '2026-12-14'], array_keys($weeks));
        $this->assertSame(0, $weeks['2026-11-23']['completed']);
        $this->assertSame(['completed' => 2, 'average_hours' => 3.0, 'median_hours' => 2.0, 'p90_hours' => 4.0], $weeks['2026-11-30']);
        $this->assertSame(['completed' => 0, 'average_hours' => null, 'median_hours' => null, 'p90_hours' => null], $weeks['2026-12-07']);
        $this->assertSame(1, $weeks['2026-12-14']['completed']);
    }
}
