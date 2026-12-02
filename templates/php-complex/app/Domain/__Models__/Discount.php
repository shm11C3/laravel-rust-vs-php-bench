<?php

namespace App\Domain\__Models__;

use Brick\Math\BigDecimal;

final readonly class Discount
{
    private function __construct(
        public DiscountType $type,
        public ?BigDecimal $value = null,
        public int $buy = 0,
        public int $free = 0,
    ) {}

    public static function none(): self
    {
        return new self(DiscountType::None);
    }

    public static function percent(string $percent): self
    {
        return new self(DiscountType::Percent, BigDecimal::of($percent));
    }

    public static function fixed(string $amount): self
    {
        return new self(DiscountType::Fixed, BigDecimal::of($amount));
    }

    public static function buyXGetY(int $buy, int $free): self
    {
        return new self(DiscountType::BuyXGetY, buy: $buy, free: $free);
    }
}
