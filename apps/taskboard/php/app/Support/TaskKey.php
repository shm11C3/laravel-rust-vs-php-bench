<?php

namespace App\Support;

/**
 * Task keys like "WEB-12": the project key, a dash and the task number.
 */
final class TaskKey
{
    /**
     * Reads a key case-insensitively; the project key comes back in upper case.
     *
     * @return array{key: string, number: int}|null
     */
    public static function parse(string $value): ?array
    {
        if (preg_match('/^([A-Za-z]{2,6})-(\d{1,9})$/', trim($value), $parts) !== 1) {
            return null;
        }

        return ['key' => strtoupper($parts[1]), 'number' => (int) $parts[2]];
    }

    public static function format(string $projectKey, int $number): string
    {
        return sprintf('%s-%d', $projectKey, $number);
    }
}
