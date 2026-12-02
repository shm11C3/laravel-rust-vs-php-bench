<?php

namespace App\Support;

final class PlanLimit
{
    /**
     * Whether a plan allowing $limit (null = unlimited) has room for one more after $used.
     */
    public static function allows(?int $limit, int $used): bool
    {
        return $limit === null || $used < $limit;
    }
}
