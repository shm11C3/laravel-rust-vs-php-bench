<?php

namespace Tests\Unit;

use App\Support\Slug;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class SlugTest extends TestCase
{
    /**
     * @return array<string, array{string, string}>
     */
    public static function names(): array
    {
        return [
            'simple' => ['Acme', 'acme'],
            'spaces and punctuation' => ['Acme  Inc!', 'acme-inc'],
            'leading and trailing junk' => ['  --Hello World--  ', 'hello-world'],
            'digits kept' => ['Team 42', 'team-42'],
            'non-ascii letters are replaced' => ['Café Ünïcode', 'caf-n-code'],
            'only symbols' => ['!!!', 'org'],
            'only non-ascii' => ['日本語', 'org'],
            'empty' => ['', 'org'],
        ];
    }

    #[Test]
    #[DataProvider('names')]
    public function it_builds_a_slug_from_a_name(string $name, string $expected): void
    {
        $this->assertSame($expected, Slug::fromName($name));
    }

    #[Test]
    public function it_keeps_the_base_when_it_is_free(): void
    {
        $this->assertSame('acme', Slug::unique('acme', ['acme-2', 'other']));
    }

    #[Test]
    public function it_appends_the_first_free_number(): void
    {
        $this->assertSame('acme-2', Slug::unique('acme', ['acme']));
        $this->assertSame('acme-4', Slug::unique('acme', ['acme', 'acme-2', 'acme-3']));
        $this->assertSame('acme-3', Slug::unique('acme', ['acme', 'acme-2', 'acme-4']));
    }

    #[Test]
    public function it_accepts_any_iterable(): void
    {
        $this->assertSame('org-2', Slug::unique('org', new \ArrayIterator(['org'])));
    }
}
