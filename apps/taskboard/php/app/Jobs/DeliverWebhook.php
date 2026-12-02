<?php

namespace App\Jobs;

use App\Models\Webhook;
use App\Support\WebhookSignature;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Response;
use Illuminate\Support\Facades\Http;
use RuntimeException;

/**
 * POSTs a signed event payload to a webhook, recording every attempt. A failed attempt
 * throws so the queue retries it, up to three attempts in all.
 */
class DeliverWebhook implements ShouldQueue
{
    use Queueable;

    public int $tries = 3;

    /**
     * @var list<int> seconds to wait before the second and third attempts
     */
    public array $backoff = [10, 60];

    public bool $deleteWhenMissingModels = true;

    /**
     * @param  array{event: string, occurred_at: string, data: array<string, mixed>}  $payload
     */
    public function __construct(public Webhook $webhook, public array $payload) {}

    public function handle(): void
    {
        if (! $this->webhook->enabled) {
            return;
        }

        $response = $this->post(json_encode($this->payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR));
        $succeeded = $response?->successful() ?? false;

        $this->webhook->deliveries()->create([
            'event' => $this->payload['event'],
            'payload' => $this->payload,
            'status_code' => $response?->status(),
            'attempted_at' => now(),
            'succeeded' => $succeeded,
        ]);

        if (! $succeeded) {
            throw new RuntimeException(sprintf(
                'Delivering %s to webhook %d failed (%s).',
                $this->payload['event'],
                $this->webhook->id,
                $response === null ? 'no response' : 'status '.$response->status(),
            ));
        }

        $this->webhook->update(['last_delivered_at' => now()]);
    }

    /**
     * @return Response|null null when the receiver could not be reached in time
     */
    private function post(string $body): ?Response
    {
        try {
            return Http::timeout(10)
                ->withHeaders([WebhookSignature::HEADER => WebhookSignature::sign($body, $this->webhook->secret)])
                ->withBody($body, 'application/json')
                ->post($this->webhook->url);
        } catch (ConnectionException) {
            return null;
        }
    }
}
