<?php

namespace Tests\Unit;

use App\Enums\Plan;
use App\Support\PlanLimit;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class PlanLimitTest extends TestCase
{
    /**
     * @return array<string, array{?int, int, bool}>
     */
    public static function cases(): array
    {
        return [
            'unlimited' => [null, 10000, true],
            'below the limit' => [3, 2, true],
            'at the limit' => [3, 3, false],
            'over the limit' => [3, 4, false],
            'nothing used' => [5, 0, true],
        ];
    }

    #[Test]
    #[DataProvider('cases')]
    public function it_decides_whether_there_is_room_for_one_more(?int $limit, int $used, bool $allowed): void
    {
        $this->assertSame($allowed, PlanLimit::allows($limit, $used));
    }

    #[Test]
    public function each_plan_has_its_limits(): void
    {
        $this->assertSame([3, 5], [Plan::Free->projectsLimit(), Plan::Free->membersLimit()]);
        $this->assertSame([50, 50], [Plan::Team->projectsLimit(), Plan::Team->membersLimit()]);
        $this->assertSame([null, null], [Plan::Business->projectsLimit(), Plan::Business->membersLimit()]);
    }
}
