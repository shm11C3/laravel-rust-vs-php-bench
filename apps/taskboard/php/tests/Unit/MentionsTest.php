<?php

namespace Tests\Unit;

use App\Support\Mentions;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class MentionsTest extends TestCase
{
    private const MEMBERS = [
        1 => 'Ada Lovelace',
        2 => 'Grace Hopper',
        3 => 'bob',
        4 => 'Mary-Jane O.Neil',
    ];

    #[Test]
    public function it_extracts_unique_lowercased_handles(): void
    {
        $this->assertSame(
            ['adalovelace', 'bob', 'mary-jane'],
            Mentions::handles('Hi @AdaLovelace and @bob, cc @mary-jane and @BOB again. mail@ is not a handle'),
        );
    }

    #[Test]
    public function it_matches_names_without_whitespace_ignoring_case(): void
    {
        $this->assertSame([1, 2], Mentions::resolve('@adalovelace please pair with @GraceHopper', self::MEMBERS, authorId: 3));
    }

    #[Test]
    public function it_keeps_dots_and_hyphens_in_handles(): void
    {
        $this->assertSame([4], Mentions::resolve('ping @Mary-JaneO.Neil', self::MEMBERS, authorId: 1));
    }

    #[Test]
    public function it_excludes_the_author_and_duplicates(): void
    {
        $this->assertSame([3], Mentions::resolve('@adalovelace @bob @bob', self::MEMBERS, authorId: 1));
    }

    #[Test]
    public function it_ignores_people_outside_the_member_list(): void
    {
        $this->assertSame([], Mentions::resolve('@linus what do you think?', self::MEMBERS, authorId: 1));
        $this->assertSame([], Mentions::resolve('no mentions here', self::MEMBERS, authorId: 1));
    }

    #[Test]
    public function trailing_punctuation_is_part_of_the_handle(): void
    {
        $this->assertSame([], Mentions::resolve('thanks @bob.', self::MEMBERS, authorId: 1));
        $this->assertSame([3], Mentions::resolve('thanks @bob!', self::MEMBERS, authorId: 1));
    }
}
