<?php

namespace App\Services\__Models__;

final readonly class Customer
{
    public function __construct(
        public int $id,
        public Address $address,
    ) {}

    public function toArray(): array
    {
        return ['id' => $this->id, 'address' => $this->address->toArray()];
    }
}
