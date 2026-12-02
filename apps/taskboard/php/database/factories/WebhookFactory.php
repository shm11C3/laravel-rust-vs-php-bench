<?php

namespace Database\Factories;

use App\Enums\WebhookEvent;
use App\Models\Organization;
use App\Models\Webhook;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<Webhook>
 */
class WebhookFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'organization_id' => Organization::factory(),
            'url' => fake()->url(),
            'secret' => Webhook::generateSecret(),
            'events' => [WebhookEvent::TaskCreated->value],
            'enabled' => true,
        ];
    }
}
