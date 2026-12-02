<?php

namespace App\Enums;

use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;

enum Recurrence: string
{
    case None = 'none';
    case Daily = 'daily';
    case Weekly = 'weekly';
    case Monthly = 'monthly';

    /**
     * Monthly recurrences clamp to the end of shorter months, and a due date on the
     * last day of a month stays on the last day (Apr 30 -> May 31).
     */
    public function nextDueAfter(CarbonInterface $date): ?CarbonImmutable
    {
        $date = CarbonImmutable::instance($date)->startOfDay();

        return match ($this) {
            self::None => null,
            self::Daily => $date->addDay(),
            self::Weekly => $date->addWeek(),
            self::Monthly => $date->isLastOfMonth()
                ? $date->addMonthNoOverflow()->endOfMonth()->startOfDay()
                : $date->addMonthNoOverflow(),
        };
    }
}
