<?php

namespace App\Enums;

enum ConditionField: string
{
    case Priority = 'priority';
    case Label = 'label';
    case Column = 'column';
    case Assignee = 'assignee';
}
