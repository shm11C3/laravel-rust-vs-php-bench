<?php

namespace App\Services\__Models__;

use Brick\Math\BigDecimal;

final readonly class QuoteResponse
{
    /**
     * @param  list<QuoteLine>  $lines
     * @param  list<string>  $warnings
     */
    public function __construct(
        public string $reference,
        public string $currency,
        public BigDecimal $total,
        public array $lines,
        public array $warnings,
        public ?string $expiresAt,
    ) {}

    public static function fromArray(array $data): self
    {
        return new self(
            $data['reference'],
            $data['currency'],
            BigDecimal::of($data['total']),
            array_map(QuoteLine::fromArray(...), $data['lines']),
            $data['warnings'] ?? [],
            $data['expires_at'] ?? null,
        );
    }
}
