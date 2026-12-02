<?php

namespace App\Http\Middleware;

use App\Enums\TokenAbility;
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Refuses API requests whose token lacks the ability, e.g. `ability:write`.
 */
class RequireTokenAbility
{
    public function handle(Request $request, Closure $next, string $ability): Response
    {
        $token = $request->user()?->currentApiToken();

        abort_unless($token?->allows(TokenAbility::from($ability)), 403, "This token does not have the {$ability} ability.");

        return $next($request);
    }
}
