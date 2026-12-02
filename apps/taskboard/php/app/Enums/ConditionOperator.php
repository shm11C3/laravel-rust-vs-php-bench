<?php

namespace App\Enums;

enum ConditionOperator: string
{
    case Is = 'is';
    case IsNot = 'is_not';
    case IsSet = 'is_set';
    case IsNotSet = 'is_not_set';

    /**
     * Whether the condition compares against a value (is_set / is_not_set only check presence).
     */
    public function takesValue(): bool
    {
        return $this === self::Is || $this === self::IsNot;
    }
}
