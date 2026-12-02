<?php

namespace App\Enums;

enum AutomationTrigger: string
{
    case TaskCreated = 'task_created';
    case TaskMoved = 'task_moved';
    case TaskCompleted = 'task_completed';
    case DueSoon = 'due_soon';
}
