<?php

namespace App\Enums;

enum NotificationKind: string
{
    case TaskAssigned = 'task_assigned';
    case Mentioned = 'mentioned';
    case Commented = 'commented';
    case DueSoon = 'due_soon';
}
