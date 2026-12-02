<?php

namespace App\Services\__Models__;

use Brick\Math\BigDecimal;

final readonly class QuoteLine
{
    public function __construct(
        public string $sku,
        public string $description,
        public BigDecimal $unitPrice,
        public int $quantity,
    ) {}

    public static function fromArray(array $data): self
    {
        return new self(
            $data['sku'],
            $data['description'],
            BigDecimal::of($data['unit_price']),
            (int) $data['quantity'],
        );
    }

    public function toArray(): array
    {
        return [
            'sku' => $this->sku,
            'description' => $this->description,
            'unit_price' => (string) $this->unitPrice,
            'quantity' => $this->quantity,
        ];
    }
}
