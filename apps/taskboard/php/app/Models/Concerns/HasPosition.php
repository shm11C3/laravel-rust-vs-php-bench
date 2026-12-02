<?php

namespace App\Models\Concerns;

/**
 * Persists an ordering computed by App\Support\Ordering.
 */
trait HasPosition
{
    /**
     * @param  list<int>  $orderedIds
     */
    public static function resequence(array $orderedIds): void
    {
        foreach ($orderedIds as $position => $id) {
            static::query()->whereKey($id)->where('position', '!=', $position)->update(['position' => $position]);
        }
    }
}
