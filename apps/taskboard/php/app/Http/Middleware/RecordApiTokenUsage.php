<?php

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Stamps last_used_at on the request's token after every successful API response.
 */
class RecordApiTokenUsage
{
    public function handle(Request $request, Closure $next): Response
    {
        $response = $next($request);

        $token = $request->user()?->currentApiToken();

        if ($token !== null && $response->isSuccessful()) {
            $token->forceFill(['last_used_at' => now()])->save();
        }

        return $response;
    }
}
