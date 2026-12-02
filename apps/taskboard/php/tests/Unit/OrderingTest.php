<?php

namespace Tests\Unit;

use App\Support\Ordering;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class OrderingTest extends TestCase
{
    /**
     * @return array<string, array{list<int>, int, ?int, list<int>}>
     */
    public static function moves(): array
    {
        return [
            'to the front' => [[1, 2, 3, 4], 3, 0, [3, 1, 2, 4]],
            'to the end' => [[1, 2, 3, 4], 1, 3, [2, 3, 4, 1]],
            'forward by one' => [[1, 2, 3, 4], 2, 2, [1, 3, 2, 4]],
            'backward by one' => [[1, 2, 3, 4], 3, 1, [1, 3, 2, 4]],
            'to its own index' => [[1, 2, 3], 2, 1, [1, 2, 3]],
            'out of range goes last' => [[1, 2, 3], 1, 99, [2, 3, 1]],
            'null goes last' => [[1, 2, 3], 2, null, [1, 3, 2]],
            'negative goes first' => [[1, 2, 3], 3, -5, [3, 1, 2]],
            'inserting a new id' => [[1, 2, 3], 9, 1, [1, 9, 2, 3]],
            'appending a new id' => [[1, 2], 9, null, [1, 2, 9]],
            'into an empty list' => [[], 9, 4, [9]],
        ];
    }

    /**
     * @param  list<int>  $ids
     * @param  list<int>  $expected
     */
    #[Test]
    #[DataProvider('moves')]
    public function it_moves_an_id_to_a_position(array $ids, int $id, ?int $position, array $expected): void
    {
        $this->assertSame($expected, Ordering::move($ids, $id, $position));
    }

    #[Test]
    public function it_removes_an_id_and_closes_the_gap(): void
    {
        $this->assertSame([1, 3], Ordering::without([1, 2, 3], 2));
        $this->assertSame([1, 2, 3], Ordering::without([1, 2, 3], 7));
    }
}
