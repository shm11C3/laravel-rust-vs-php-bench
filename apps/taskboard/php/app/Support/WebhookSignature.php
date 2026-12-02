<?php

namespace App\Support;

final class WebhookSignature
{
    public const HEADER = 'X-Taskboard-Signature';

    /**
     * The header value receivers check: "sha256=" and the hex HMAC-SHA256 of the raw body.
     */
    public static function sign(string $body, string $secret): string
    {
        return 'sha256='.hash_hmac('sha256', $body, $secret);
    }
}
