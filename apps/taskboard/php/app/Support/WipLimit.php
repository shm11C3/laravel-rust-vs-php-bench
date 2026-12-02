<?php

namespace App\Support;

final class WipLimit
{
    /**
     * Whether a column with this limit and this many open tasks refuses another task.
     */
    public static function reached(?int $limit, int $openTasks): bool
    {
        return $limit !== null && $openTasks >= $limit;
    }
}
