<?php

namespace App\Support;

final class Mentions
{
    public const PATTERN = '/@([A-Za-z0-9_.\-]+)/';

    /**
     * @return list<string> lowercased handles in order of first appearance
     */
    public static function handles(string $body): array
    {
        preg_match_all(self::PATTERN, $body, $matches);

        return array_values(array_unique(array_map(strtolower(...), $matches[1])));
    }

    /**
     * Picks the members whose name, without whitespace, matches a handle (ignoring case).
     *
     * @param  iterable<int, string>  $members  user id => name
     * @return list<int> sorted user ids, never including the author
     */
    public static function resolve(string $body, iterable $members, int $authorId): array
    {
        $handles = array_flip(self::handles($body));

        if ($handles === []) {
            return [];
        }

        $ids = [];
        foreach ($members as $id => $name) {
            if ($id !== $authorId && isset($handles[self::normalize($name)])) {
                $ids[] = $id;
            }
        }

        sort($ids);

        return array_values(array_unique($ids));
    }

    public static function normalize(string $name): string
    {
        return mb_strtolower((string) preg_replace('/\s+/u', '', $name));
    }
}
