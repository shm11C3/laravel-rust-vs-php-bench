<?php

namespace App\Domain\__Models__;

use Brick\Math\BigDecimal;

final readonly class Quote
{
    public function __construct(
        public BigDecimal $subtotal,
        public BigDecimal $discount,
        public BigDecimal $tax,
        public BigDecimal $total,
    ) {}
}
