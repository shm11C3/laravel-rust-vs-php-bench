<?php

namespace Tests\Unit;

use App\Support\WipLimit;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class WipLimitTest extends TestCase
{
    /**
     * @return array<string, array{?int, int, bool}>
     */
    public static function cases(): array
    {
        return [
            'no limit' => [null, 100, false],
            'below the limit' => [3, 2, false],
            'at the limit' => [3, 3, true],
            'over the limit' => [3, 5, true],
            'empty column with a limit' => [1, 0, false],
        ];
    }

    #[Test]
    #[DataProvider('cases')]
    public function it_decides_whether_a_column_is_full(?int $limit, int $openTasks, bool $reached): void
    {
        $this->assertSame($reached, WipLimit::reached($limit, $openTasks));
    }
}
