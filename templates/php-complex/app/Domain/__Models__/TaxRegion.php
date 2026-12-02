<?php

namespace App\Domain\__Models__;

use Brick\Math\BigDecimal;

enum TaxRegion
{
    case Domestic;
    case Reduced;
    case Exempt;

    public function rate(): BigDecimal
    {
        return match ($this) {
            self::Domestic => BigDecimal::of('0.10'),
            self::Reduced => BigDecimal::of('0.08'),
            self::Exempt => BigDecimal::zero(),
        };
    }
}
