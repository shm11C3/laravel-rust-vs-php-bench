<?php

namespace Database\Factories;

use App\Enums\NotificationKind;
use App\Models\User;
use App\Models\UserNotification;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<UserNotification>
 */
class UserNotificationFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'user_id' => User::factory(),
            'kind' => NotificationKind::TaskAssigned,
            'task_id' => null,
            'data' => [
                'task_key' => 'ABC-1',
                'task_title' => fake()->sentence(4),
                'actor_name' => fake()->name(),
            ],
        ];
    }

    public function read(): static
    {
        return $this->state(['read_at' => now()]);
    }
}
