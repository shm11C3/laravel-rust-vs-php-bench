<?php

namespace Tests\Unit;

use App\Support\DependencyGraph;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class DependencyGraphTest extends TestCase
{
    /**
     * Edges are [task, blocked by]: 1 waits on 2, 2 waits on 3, 4 waits on 3.
     *
     * @return array<string, array{int, int, bool}>
     */
    public static function cases(): array
    {
        return [
            'the same task' => [5, 5, true],
            'a direct loop' => [2, 1, true],
            'a longer loop' => [3, 1, true],
            'a new chain' => [3, 5, false],
            'a shared blocker' => [1, 3, false],
            'an unrelated branch' => [4, 1, false],
            'an existing edge again' => [1, 2, false],
        ];
    }

    #[Test]
    #[DataProvider('cases')]
    public function it_detects_cycles(int $taskId, int $blockedById, bool $cycle): void
    {
        $edges = [[1, 2], [2, 3], [4, 3]];

        $this->assertSame($cycle, DependencyGraph::wouldCreateCycle($edges, $taskId, $blockedById));
    }

    #[Test]
    public function it_terminates_on_graphs_that_already_loop(): void
    {
        $this->assertFalse(DependencyGraph::wouldCreateCycle([[1, 2], [2, 1]], 9, 1));
    }

    #[Test]
    public function an_empty_graph_has_no_cycles(): void
    {
        $this->assertFalse(DependencyGraph::wouldCreateCycle([], 1, 2));
    }
}
