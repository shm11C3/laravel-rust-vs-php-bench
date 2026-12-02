<?php

namespace App\Domain\__Models__;

use Brick\Math\BigDecimal;
use Brick\Math\RoundingMode;

class Pricing
{
    /**
     * @param  list<LineItem>  $items
     */
    public static function quote(array $items, Discount $discount, TaxRegion $region): Quote
    {
        $subtotal = array_reduce(
            $items,
            fn (BigDecimal $sum, LineItem $item) => $sum->plus($item->unitPrice->multipliedBy($item->quantity)),
            BigDecimal::zero(),
        );
        $discountAmount = self::discountAmount($items, $subtotal, $discount);
        $taxable = $subtotal->minus($discountAmount);
        $tax = $taxable->multipliedBy($region->rate())->toScale(0, RoundingMode::HalfEven);

        return new Quote($subtotal, $discountAmount, $tax, $taxable->plus($tax));
    }

    /**
     * @param  list<LineItem>  $items
     */
    private static function discountAmount(array $items, BigDecimal $subtotal, Discount $discount): BigDecimal
    {
        $amount = match ($discount->type) {
            DiscountType::None => BigDecimal::zero(),
            DiscountType::Percent => $subtotal->multipliedBy($discount->value)->dividedBy(100, 0, RoundingMode::HalfEven),
            DiscountType::Fixed => $discount->value,
            DiscountType::BuyXGetY => array_reduce(
                $items,
                fn (BigDecimal $sum, LineItem $item) => $sum->plus(
                    $item->unitPrice->multipliedBy(intdiv($item->quantity, $discount->buy + $discount->free) * $discount->free),
                ),
                BigDecimal::zero(),
            ),
        };

        if ($amount->isGreaterThan($subtotal)) {
            throw new DiscountTooLarge;
        }

        return $amount;
    }
}
