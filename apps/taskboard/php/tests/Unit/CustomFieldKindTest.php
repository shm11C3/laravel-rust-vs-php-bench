<?php

namespace Tests\Unit;

use App\Enums\CustomFieldKind;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class CustomFieldKindTest extends TestCase
{
    /**
     * @return array<string, array{CustomFieldKind, mixed}>
     */
    public static function validValues(): array
    {
        return [
            'text' => [CustomFieldKind::Text, 'Acme'],
            'empty text' => [CustomFieldKind::Text, ''],
            'text at the limit' => [CustomFieldKind::Text, str_repeat('é', 500)],
            'integer' => [CustomFieldKind::Number, 42],
            'negative decimal' => [CustomFieldKind::Number, -1.25],
            'numeric string' => [CustomFieldKind::Number, '3.50'],
            'date' => [CustomFieldKind::Date, '2028-02-29'],
            'select option' => [CustomFieldKind::Select, 'M'],
        ];
    }

    #[Test]
    #[DataProvider('validValues')]
    public function values_of_the_right_kind_pass(CustomFieldKind $kind, mixed $value): void
    {
        $this->assertNull($kind->problemWith($value, ['S', 'M', 'L']));
    }

    /**
     * @return array<string, array{CustomFieldKind, mixed}>
     */
    public static function invalidValues(): array
    {
        return [
            'text too long' => [CustomFieldKind::Text, str_repeat('a', 501)],
            'number as text' => [CustomFieldKind::Text, 5],
            'word as number' => [CustomFieldKind::Number, 'five'],
            'number with exponent' => [CustomFieldKind::Number, '1e3'],
            'number with trailing dot' => [CustomFieldKind::Number, '1.'],
            'boolean as number' => [CustomFieldKind::Number, true],
            'infinity' => [CustomFieldKind::Number, INF],
            'impossible date' => [CustomFieldKind::Date, '2026-02-29'],
            'date with time' => [CustomFieldKind::Date, '2026-02-01 10:00'],
            'loose date' => [CustomFieldKind::Date, '2026-2-1'],
            'unknown option' => [CustomFieldKind::Select, 'XL'],
            'option in other case' => [CustomFieldKind::Select, 'm'],
            'array' => [CustomFieldKind::Select, ['M']],
        ];
    }

    #[Test]
    #[DataProvider('invalidValues')]
    public function values_of_the_wrong_kind_are_explained(CustomFieldKind $kind, mixed $value): void
    {
        $this->assertIsString($kind->problemWith($value, ['S', 'M', 'L']));
    }
}
