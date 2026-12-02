<?php

namespace App\Models;

use App\Enums\TokenAbility;
use Database\Factories\ApiTokenFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Str;

/**
 * A personal access token for the JSON API. Only the SHA-256 of the plain text is stored;
 * the plain text is shown once, right after the token is created.
 */
#[Fillable(['user_id', 'name', 'token_hash', 'abilities', 'last_used_at', 'expires_at'])]
#[Hidden(['token_hash'])]
class ApiToken extends Model
{
    /** @use HasFactory<ApiTokenFactory> */
    use HasFactory;

    public const PREFIX = 'tb_';

    /**
     * @return BelongsTo<User, $this>
     */
    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    public static function generatePlainText(): string
    {
        return self::PREFIX.Str::random(40);
    }

    public static function hash(string $plainText): string
    {
        return hash('sha256', $plainText);
    }

    /**
     * The unexpired token with this plain text, if any.
     */
    public static function findUsable(string $plainText): ?self
    {
        $token = static::query()->with('user')->firstWhere('token_hash', self::hash($plainText));

        return $token === null || $token->isExpired() ? null : $token;
    }

    public function allows(TokenAbility $ability): bool
    {
        return in_array($ability->value, $this->abilities, true);
    }

    public function isExpired(): bool
    {
        return $this->expires_at !== null && $this->expires_at->isPast();
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'abilities' => 'array',
            'last_used_at' => 'datetime',
            'expires_at' => 'datetime',
        ];
    }
}
