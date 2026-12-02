<?php

namespace App\Support;

final class MilestoneProgress
{
    /**
     * The percentage is rounded half away from zero, and 0 when there are no tasks.
     *
     * @return array{total: int, done: int, percent: int}
     */
    public static function of(int $total, int $done): array
    {
        return [
            'total' => $total,
            'done' => $done,
            'percent' => $total === 0 ? 0 : (int) round($done / $total * 100),
        ];
    }
}
