<?php

namespace App\Services\__Models__;

use App\Models\__Model__;
use Brick\Math\BigDecimal;
use Illuminate\Support\Facades\Http;

class QuoteClient
{
    private const QUOTE_URL = 'https://pricing.example.test/v1/__models__/quotes';

    public function fetch(__Model__ $__model__): QuoteResponse
    {
        $request = new QuoteRequest(
            reference: "__model__-{$__model__->id}",
            title: $__model__->title,
            currency: 'JPY',
            region: 'domestic',
            customer: new Customer(
                id: $__model__->user_id,
                address: new Address('1-1 Chiyoda', null, 'Tokyo', '100-0001', 'JP'),
            ),
            lines: [
                new QuoteLine("sku-__model__-{$__model__->id}", $__model__->title, BigDecimal::of(1000), 1),
            ],
            metadata: ['source' => 'app'],
        );

        $response = Http::post(self::QUOTE_URL, $request->toArray())->throw();

        return QuoteResponse::fromArray($response->json());
    }
}
