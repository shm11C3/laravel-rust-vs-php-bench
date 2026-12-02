<?php

namespace App\Enums;

enum Plan: string
{
    case Free = 'free';
    case Team = 'team';
    case Business = 'business';

    /**
     * Active (unarchived) projects allowed; null means unlimited.
     */
    public function projectsLimit(): ?int
    {
        return match ($this) {
            self::Free => 3,
            self::Team => 50,
            self::Business => null,
        };
    }

    /**
     * Seats allowed: memberships plus pending invitations; null means unlimited.
     */
    public function membersLimit(): ?int
    {
        return match ($this) {
            self::Free => 5,
            self::Team => 50,
            self::Business => null,
        };
    }
}
