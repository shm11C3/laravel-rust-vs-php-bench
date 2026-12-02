<?php

namespace App\Domain\__Models__;

enum Role
{
    case Viewer;
    case Editor;
    case Approver;
    case Admin;

    public function can(Action $action): bool
    {
        return match ($action) {
            Action::Submit, Action::Reopen => in_array($this, [self::Editor, self::Admin], true),
            Action::Approve, Action::Reject => in_array($this, [self::Approver, self::Admin], true),
            Action::Archive => $this === self::Admin,
        };
    }
}
