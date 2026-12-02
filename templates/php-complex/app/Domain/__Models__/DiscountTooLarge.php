<?php

namespace App\Domain\__Models__;

use DomainException;

class DiscountTooLarge extends DomainException
{
    public function __construct()
    {
        parent::__construct('The discount is larger than the subtotal.');
    }
}
