<?php

namespace App\Support;

/**
 * Task dependencies as a directed graph: an edge points from a task to a task blocking it.
 */
final class DependencyGraph
{
    /**
     * Whether making $taskId wait for $blockedById closes a loop, i.e. whether $taskId is
     * already reachable from $blockedById by following blockers (or they are the same task).
     *
     * @param  iterable<array{int, int}>  $edges  [task id, blocked-by id] pairs
     */
    public static function wouldCreateCycle(iterable $edges, int $taskId, int $blockedById): bool
    {
        $blockers = [];
        foreach ($edges as [$task, $blocker]) {
            $blockers[$task][] = $blocker;
        }

        $pending = [$blockedById];
        $seen = [];

        while ($pending !== []) {
            $current = array_pop($pending);

            if ($current === $taskId) {
                return true;
            }

            if (isset($seen[$current])) {
                continue;
            }

            $seen[$current] = true;
            array_push($pending, ...($blockers[$current] ?? []));
        }

        return false;
    }
}
