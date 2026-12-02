<?php

namespace Tests\Unit;

use App\Support\Excerpt;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class ExcerptTest extends TestCase
{
    #[Test]
    public function short_texts_are_returned_whole(): void
    {
        $this->assertSame('Deploy on Friday', Excerpt::around('Deploy on Friday', 'friday'));
    }

    #[Test]
    public function it_keeps_forty_characters_on_each_side_of_the_match(): void
    {
        $text = str_repeat('a', 50).'NEEDLE'.str_repeat('b', 50);

        $this->assertSame(str_repeat('a', 40).'NEEDLE'.str_repeat('b', 40), Excerpt::around($text, 'needle'));
    }

    #[Test]
    public function it_counts_characters_not_bytes(): void
    {
        $text = str_repeat('あ', 45).'検索'.str_repeat('い', 45);

        $this->assertSame(str_repeat('あ', 40).'検索'.str_repeat('い', 40), Excerpt::around($text, '検索'));
    }

    #[Test]
    public function the_radius_is_cut_at_the_edges(): void
    {
        $this->assertSame('Bug in login'.str_repeat('.', 31), Excerpt::around('Bug in login'.str_repeat('.', 60), 'bug'));
    }

    #[Test]
    public function without_a_match_it_starts_at_the_beginning(): void
    {
        $this->assertSame(str_repeat('x', 82), Excerpt::around(str_repeat('x', 100), 'zz'));
    }
}
