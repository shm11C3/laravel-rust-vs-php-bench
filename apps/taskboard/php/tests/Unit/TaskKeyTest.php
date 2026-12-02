<?php

namespace Tests\Unit;

use App\Support\TaskKey;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class TaskKeyTest extends TestCase
{
    /**
     * @return array<string, array{string, array{key: string, number: int}|null}>
     */
    public static function cases(): array
    {
        return [
            'a key' => ['WEB-12', ['key' => 'WEB', 'number' => 12]],
            'lower case' => ['web-7', ['key' => 'WEB', 'number' => 7]],
            'surrounding spaces' => [' API-1 ', ['key' => 'API', 'number' => 1]],
            'six letters' => ['ABCDEF-3', ['key' => 'ABCDEF', 'number' => 3]],
            'too short a project key' => ['W-1', null],
            'too long a project key' => ['ABCDEFG-1', null],
            'no number' => ['WEB-', null],
            'digits in the project key' => ['W3B-1', null],
            'extra text' => ['WEB-12 login', null],
            'plain words' => ['login', null],
        ];
    }

    /**
     * @param  array{key: string, number: int}|null  $expected
     */
    #[Test]
    #[DataProvider('cases')]
    public function it_parses_task_keys(string $value, ?array $expected): void
    {
        $this->assertSame($expected, TaskKey::parse($value));
    }

    #[Test]
    public function it_formats_task_keys(): void
    {
        $this->assertSame('WEB-12', TaskKey::format('WEB', 12));
    }
}
