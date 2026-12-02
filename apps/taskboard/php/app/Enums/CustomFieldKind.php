<?php

namespace App\Enums;

/**
 * What a custom field holds. Values are always stored as strings.
 */
enum CustomFieldKind: string
{
    case Text = 'text';
    case Number = 'number';
    case Date = 'date';
    case Select = 'select';

    public const MAX_TEXT_LENGTH = 500;

    /**
     * Why a (non-null) value doesn't fit this kind, or null when it does.
     *
     * @param  list<string>  $options  the choices of a select field
     */
    public function problemWith(mixed $value, array $options = []): ?string
    {
        return match ($this) {
            self::Text => is_string($value) && mb_strlen($value) <= self::MAX_TEXT_LENGTH
                ? null : 'The value must be text of at most '.self::MAX_TEXT_LENGTH.' characters.',
            self::Number => self::isNumber($value) ? null : 'The value must be a number.',
            self::Date => self::isDate($value) ? null : 'The value must be a date in YYYY-MM-DD format.',
            self::Select => is_string($value) && in_array($value, $options, true)
                ? null : 'The value must be one of the field\'s options.',
        };
    }

    private static function isNumber(mixed $value): bool
    {
        return match (true) {
            is_int($value) => true,
            is_float($value) => is_finite($value),
            is_string($value) => preg_match('/^-?\d+(\.\d+)?$/', $value) === 1,
            default => false,
        };
    }

    private static function isDate(mixed $value): bool
    {
        if (! is_string($value) || preg_match('/^(\d{4})-(\d{2})-(\d{2})$/', $value, $parts) !== 1) {
            return false;
        }

        return checkdate((int) $parts[2], (int) $parts[3], (int) $parts[1]);
    }
}
