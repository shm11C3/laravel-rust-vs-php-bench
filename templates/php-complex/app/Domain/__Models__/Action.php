<?php

namespace App\Domain\__Models__;

enum Action
{
    case Submit;
    case Approve;
    case Reject;
    case Reopen;
    case Archive;
}
