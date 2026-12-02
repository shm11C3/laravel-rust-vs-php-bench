<?php

namespace App\Models;

use App\Models\Concerns\Auditable;
use Database\Factories\WebhookFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Fillable(['organization_id', 'url', 'secret', 'events', 'enabled', 'last_delivered_at'])]
#[Hidden(['secret'])]
class Webhook extends Model
{
    /** @use HasFactory<WebhookFactory> */
    use Auditable, HasFactory;

    /**
     * @return BelongsTo<Organization, $this>
     */
    public function organization(): BelongsTo
    {
        return $this->belongsTo(Organization::class);
    }

    /**
     * @return HasMany<WebhookDelivery, $this>
     */
    public function deliveries(): HasMany
    {
        return $this->hasMany(WebhookDelivery::class);
    }

    /**
     * The five latest delivery attempts.
     *
     * @return HasMany<WebhookDelivery, $this>
     */
    public function recentDeliveries(): HasMany
    {
        return $this->deliveries()->latest('attempted_at')->latest('id')->limit(5);
    }

    public static function generateSecret(): string
    {
        return bin2hex(random_bytes(32));
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'events' => 'array',
            'enabled' => 'boolean',
            'last_delivered_at' => 'datetime',
        ];
    }
}
