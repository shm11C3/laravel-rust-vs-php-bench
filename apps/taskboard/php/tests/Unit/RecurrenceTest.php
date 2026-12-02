<?php

namespace Tests\Unit;

use App\Enums\Recurrence;
use Carbon\CarbonImmutable;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class RecurrenceTest extends TestCase
{
    /**
     * @return array<string, array{Recurrence, string, string}>
     */
    public static function schedules(): array
    {
        return [
            'daily' => [Recurrence::Daily, '2026-12-02', '2026-12-03'],
            'daily across a year' => [Recurrence::Daily, '2026-12-31', '2027-01-01'],
            'weekly' => [Recurrence::Weekly, '2026-12-02', '2026-12-09'],
            'weekly across a month' => [Recurrence::Weekly, '2026-02-25', '2026-03-04'],
            'monthly same day' => [Recurrence::Monthly, '2026-01-15', '2026-02-15'],
            'monthly clamps a missing day' => [Recurrence::Monthly, '2026-01-30', '2026-02-28'],
            'monthly clamps in a leap year' => [Recurrence::Monthly, '2028-01-30', '2028-02-29'],
            'month end stays at month end' => [Recurrence::Monthly, '2026-04-30', '2026-05-31'],
            'january 31 to february end' => [Recurrence::Monthly, '2026-01-31', '2026-02-28'],
            'january 31 to leap february end' => [Recurrence::Monthly, '2028-01-31', '2028-02-29'],
            'february end to march end' => [Recurrence::Monthly, '2026-02-28', '2026-03-31'],
            'mid february is not month end in a leap year' => [Recurrence::Monthly, '2028-02-28', '2028-03-28'],
            'december to january' => [Recurrence::Monthly, '2026-12-31', '2027-01-31'],
        ];
    }

    #[Test]
    #[DataProvider('schedules')]
    public function it_computes_the_next_due_date(Recurrence $recurrence, string $from, string $expected): void
    {
        $this->assertSame($expected, $recurrence->nextDueAfter(CarbonImmutable::parse($from))?->toDateString());
    }

    #[Test]
    public function the_time_of_day_is_dropped(): void
    {
        $next = Recurrence::Daily->nextDueAfter(CarbonImmutable::parse('2026-12-02 23:59:00'));

        $this->assertSame('2026-12-03 00:00:00', $next?->toDateTimeString());
    }

    #[Test]
    public function non_recurring_tasks_have_no_next_date(): void
    {
        $this->assertNull(Recurrence::None->nextDueAfter(CarbonImmutable::parse('2026-12-02')));
    }
}
