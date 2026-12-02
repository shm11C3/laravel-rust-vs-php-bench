<?php

namespace Tests\Feature\Jobs;

use App\Jobs\DeliverWebhook;
use App\Models\Webhook;
use App\Support\WebhookSignature;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use PHPUnit\Framework\Attributes\Test;
use RuntimeException;
use Tests\TestCase;

class DeliverWebhookTest extends TestCase
{
    private Webhook $webhook;

    /**
     * @var array{event: string, occurred_at: string, data: array<string, mixed>}
     */
    private array $payload = [
        'event' => 'task.created',
        'occurred_at' => '2026-12-02T10:00:00.000000Z',
        'data' => ['id' => 7, 'key' => 'WEB-7', 'title' => 'Ship it/now — ✓'],
    ];

    protected function setUp(): void
    {
        parent::setUp();

        $this->webhook = Webhook::factory()->create(['url' => 'https://hooks.example.com/taskboard']);
    }

    #[Test]
    public function it_posts_the_signed_payload_and_records_the_delivery(): void
    {
        Http::fake(['hooks.example.com/*' => Http::response('ok')]);

        (new DeliverWebhook($this->webhook, $this->payload))->handle();

        Http::assertSent(fn (Request $request) => $request->method() === 'POST'
            && $request->url() === 'https://hooks.example.com/taskboard'
            && $request->hasHeader('Content-Type', 'application/json')
            && json_decode($request->body(), true) === $this->payload
            && $request->header('X-Taskboard-Signature') === [WebhookSignature::sign($request->body(), $this->webhook->secret)]);

        $delivery = $this->webhook->deliveries()->sole();
        $this->assertSame('task.created', $delivery->event);
        $this->assertSame(200, $delivery->status_code);
        $this->assertTrue($delivery->succeeded);
        $this->assertEquals($this->payload, $delivery->payload);
        $this->assertNotNull($this->webhook->fresh()->last_delivered_at);
    }

    #[Test]
    public function a_failed_attempt_is_recorded_and_thrown_for_a_retry(): void
    {
        Http::fake(['*' => Http::response('nope', 503)]);

        $this->assertThrows(fn () => (new DeliverWebhook($this->webhook, $this->payload))->handle(), RuntimeException::class);

        $delivery = $this->webhook->deliveries()->sole();
        $this->assertSame(503, $delivery->status_code);
        $this->assertFalse($delivery->succeeded);
        $this->assertNull($this->webhook->fresh()->last_delivered_at);
    }

    #[Test]
    public function an_unreachable_receiver_is_recorded_without_a_status(): void
    {
        Http::fake(fn () => throw new ConnectionException('Connection timed out'));

        $this->assertThrows(fn () => (new DeliverWebhook($this->webhook, $this->payload))->handle(), RuntimeException::class);

        $delivery = $this->webhook->deliveries()->sole();
        $this->assertNull($delivery->status_code);
        $this->assertFalse($delivery->succeeded);
    }

    #[Test]
    public function every_attempt_gets_its_own_record(): void
    {
        Http::fakeSequence()->push('down', 500)->push('down', 500)->push('ok', 204);
        $job = new DeliverWebhook($this->webhook, $this->payload);

        $this->assertThrows(fn () => $job->handle(), RuntimeException::class);
        $this->assertThrows(fn () => $job->handle(), RuntimeException::class);
        $job->handle();

        $this->assertSame([500, 500, 204], $this->webhook->deliveries()->orderBy('id')->pluck('status_code')->all());
        $this->assertSame(3, $job->tries);
    }

    #[Test]
    public function disabled_webhooks_are_skipped(): void
    {
        Http::fake();
        $this->webhook->update(['enabled' => false]);

        (new DeliverWebhook($this->webhook, $this->payload))->handle();

        Http::assertNothingSent();
        $this->assertSame(0, $this->webhook->deliveries()->count());
    }
}
