<?php

namespace App\Domain\__Models__;

use Brick\Math\BigDecimal;

final readonly class LineItem
{
    public BigDecimal $unitPrice;

    public function __construct(string $unitPrice, public int $quantity)
    {
        $this->unitPrice = BigDecimal::of($unitPrice);
    }
}
