<?php

namespace Tests\Unit;

use App\Support\WebhookSignature;
use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\TestCase;

class WebhookSignatureTest extends TestCase
{
    #[Test]
    public function it_signs_the_body_with_hmac_sha256(): void
    {
        $this->assertSame(
            'sha256=f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8',
            WebhookSignature::sign('The quick brown fox jumps over the lazy dog', 'key'),
        );
    }

    #[Test]
    public function the_signature_depends_on_body_and_secret(): void
    {
        $signature = WebhookSignature::sign('{"event":"task.created"}', 'secret');

        $this->assertMatchesRegularExpression('/^sha256=[0-9a-f]{64}$/', $signature);
        $this->assertNotSame($signature, WebhookSignature::sign('{"event":"task.updated"}', 'secret'));
        $this->assertNotSame($signature, WebhookSignature::sign('{"event":"task.created"}', 'other'));
    }
}
