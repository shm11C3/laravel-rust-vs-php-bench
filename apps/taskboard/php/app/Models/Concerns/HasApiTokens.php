<?php

namespace App\Models\Concerns;

use App\Models\ApiToken;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * Personal access tokens, and the one the current API request authenticated with.
 */
trait HasApiTokens
{
    protected ?ApiToken $currentApiToken = null;

    /**
     * @return HasMany<ApiToken, $this>
     */
    public function apiTokens(): HasMany
    {
        return $this->hasMany(ApiToken::class);
    }

    public function currentApiToken(): ?ApiToken
    {
        return $this->currentApiToken;
    }

    public function withApiToken(ApiToken $token): static
    {
        $this->currentApiToken = $token;

        return $this;
    }
}
