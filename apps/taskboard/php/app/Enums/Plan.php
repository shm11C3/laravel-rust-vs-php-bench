<?php

namespace App\Enums;

enum Plan: string
{
    case Free = 'free';
    case Team = 'team';
    case Business = 'business';
}
