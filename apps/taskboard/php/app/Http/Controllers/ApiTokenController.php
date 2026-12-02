<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreApiTokenRequest;
use App\Models\ApiToken;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class ApiTokenController extends Controller
{
    public function index(Request $request): Response
    {
        return Inertia::render('Tokens/Index', [
            'tokens' => $request->user()->apiTokens()
                ->latest('id')
                ->get(['id', 'name', 'abilities', 'last_used_at', 'expires_at', 'created_at']),
        ]);
    }

    /**
     * The plain text token is flashed once and never stored.
     */
    public function store(StoreApiTokenRequest $request): RedirectResponse
    {
        $plainText = ApiToken::generatePlainText();

        $request->user()->apiTokens()->create([
            'name' => $request->validated('name'),
            'token_hash' => ApiToken::hash($plainText),
            'abilities' => $request->abilities(),
            'expires_at' => $request->expiresAt(),
        ]);

        return redirect()->route('settings.tokens.index')
            ->with('success', 'Token created. Copy it now; it won\'t be shown again.')
            ->with('token', $plainText);
    }

    public function destroy(ApiToken $token): RedirectResponse
    {
        Gate::authorize('delete', $token);

        $token->delete();

        return redirect()->route('settings.tokens.index')->with('success', 'Token revoked.');
    }
}
