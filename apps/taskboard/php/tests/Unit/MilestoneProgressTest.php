<?php

namespace Tests\Unit;

use App\Support\MilestoneProgress;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class MilestoneProgressTest extends TestCase
{
    /**
     * @return array<string, array{int, int, int}>
     */
    public static function cases(): array
    {
        return [
            'no tasks' => [0, 0, 0],
            'nothing done' => [4, 0, 0],
            'everything done' => [3, 3, 100],
            'rounds down' => [3, 1, 33],
            'rounds up' => [3, 2, 67],
            'rounds half up' => [8, 1, 13],
        ];
    }

    #[Test]
    #[DataProvider('cases')]
    public function it_reports_the_rounded_percentage(int $total, int $done, int $percent): void
    {
        $this->assertSame(['total' => $total, 'done' => $done, 'percent' => $percent], MilestoneProgress::of($total, $done));
    }
}
