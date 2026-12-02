<?php

namespace App\Support;

final class Slug
{
    public static function fromName(string $name): string
    {
        $slug = trim((string) preg_replace('/[^a-z0-9]+/', '-', strtolower($name)), '-');

        return $slug === '' ? 'org' : $slug;
    }

    /**
     * Appends -2, -3, ... until the slug is not among the taken ones.
     *
     * @param  iterable<string>  $taken
     */
    public static function unique(string $base, iterable $taken): string
    {
        $taken = array_flip([...$taken]);

        if (! isset($taken[$base])) {
            return $base;
        }

        $suffix = 2;
        while (isset($taken["{$base}-{$suffix}"])) {
            $suffix++;
        }

        return "{$base}-{$suffix}";
    }
}
