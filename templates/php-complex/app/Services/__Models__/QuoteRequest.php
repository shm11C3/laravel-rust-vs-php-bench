<?php

namespace App\Services\__Models__;

final readonly class QuoteRequest
{
    /**
     * @param  list<QuoteLine>  $lines
     * @param  array<string, string>  $metadata
     */
    public function __construct(
        public string $reference,
        public string $title,
        public string $currency,
        public string $region,
        public Customer $customer,
        public array $lines,
        public array $metadata,
    ) {}

    public function toArray(): array
    {
        return [
            'reference' => $this->reference,
            'title' => $this->title,
            'currency' => $this->currency,
            'region' => $this->region,
            'customer' => $this->customer->toArray(),
            'lines' => array_map(fn (QuoteLine $line) => $line->toArray(), $this->lines),
            'metadata' => $this->metadata,
        ];
    }
}
