<?php

namespace App\Domain\__Models__;

enum Status
{
    case Draft;
    case Submitted;
    case Approved;
    case Rejected;
    case Archived;

    public function apply(Action $action): self
    {
        return match (true) {
            $this === self::Draft && $action === Action::Submit => self::Submitted,
            $this === self::Submitted && $action === Action::Approve => self::Approved,
            $this === self::Submitted && $action === Action::Reject => self::Rejected,
            $this === self::Rejected && $action === Action::Reopen => self::Draft,
            in_array($this, [self::Approved, self::Rejected], true) && $action === Action::Archive => self::Archived,
            default => throw new InvalidTransition($this, $action),
        };
    }
}
