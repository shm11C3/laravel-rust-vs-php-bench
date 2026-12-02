<?php

namespace App\Support;

/**
 * Pure list operations for position-ordered records (columns, tasks, checklist items).
 * The index of each id in the returned list is its new position.
 */
final class Ordering
{
    /**
     * Moves (or inserts) the id to the given index. A null or out-of-range index appends it.
     *
     * @param  list<int>  $ids
     * @return list<int>
     */
    public static function move(array $ids, int $id, ?int $position = null): array
    {
        $ids = self::without($ids, $id);
        $position = $position === null ? count($ids) : max(0, min($position, count($ids)));

        array_splice($ids, $position, 0, [$id]);

        return $ids;
    }

    /**
     * @param  list<int>  $ids
     * @return list<int>
     */
    public static function without(array $ids, int $id): array
    {
        return array_values(array_filter($ids, fn (int $existing): bool => $existing !== $id));
    }
}
