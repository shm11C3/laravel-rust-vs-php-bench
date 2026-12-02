<?php

namespace App\Enums;

enum AutomationAction: string
{
    case SetAssignee = 'set_assignee';
    case AddLabel = 'add_label';
    case SetPriority = 'set_priority';
    case MoveToColumn = 'move_to_column';
    case PostComment = 'post_comment';
}
