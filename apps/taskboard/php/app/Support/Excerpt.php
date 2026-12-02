<?php

namespace App\Support;

final class Excerpt
{
    /**
     * Up to $radius characters on each side of the first case-insensitive match of $term, without
     * ellipses. When the term isn't found the excerpt starts at the beginning of the text.
     */
    public static function around(string $text, string $term, int $radius = 40): string
    {
        $position = $term === '' ? false : mb_stripos($text, $term);

        if ($position === false) {
            return mb_substr($text, 0, $radius * 2 + mb_strlen($term));
        }

        $start = max(0, $position - $radius);

        return mb_substr($text, $start, $position - $start + mb_strlen($term) + $radius);
    }
}
