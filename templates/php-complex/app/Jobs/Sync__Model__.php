<?php

namespace App\Jobs;

use App\Models\__Model__;
use App\Services\__Models__\QuoteClient;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

class Sync__Model__ implements ShouldQueue
{
    use Queueable;

    public function __construct(public __Model__ $__model__) {}

    public function handle(QuoteClient $client): void
    {
        $quote = $client->fetch($this->__model__);

        $this->__model__->update([
            'total' => (string) $quote->total,
            'external_ref' => $quote->reference,
        ]);
    }
}
