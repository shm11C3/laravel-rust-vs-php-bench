<?php

namespace App\Domain\__Models__;

enum DiscountType
{
    case None;
    case Percent;
    case Fixed;
    case BuyXGetY;
}
