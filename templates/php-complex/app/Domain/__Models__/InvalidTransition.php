<?php

namespace App\Domain\__Models__;

use DomainException;

class InvalidTransition extends DomainException
{
    public function __construct(public readonly Status $status, public readonly Action $action)
    {
        parent::__construct("A {$status->name} __model__ cannot be moved with {$action->name}.");
    }
}
