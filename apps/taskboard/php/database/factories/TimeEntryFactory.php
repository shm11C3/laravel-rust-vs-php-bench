<?php

namespace Database\Factories;

use App\Models\Task;
use App\Models\TimeEntry;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<TimeEntry>
 */
class TimeEntryFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'task_id' => Task::factory(),
            'user_id' => User::factory(),
            'spent_on' => fake()->dateTimeBetween('-2 weeks')->format('Y-m-d'),
            'minutes' => fake()->numberBetween(15, 240),
            'note' => fake()->optional()->sentence(),
        ];
    }
}
