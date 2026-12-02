<?php

namespace Database\Factories;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Models\Column;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<Task>
 */
class TaskFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'column_id' => Column::factory(),
            'project_id' => fn (array $attributes) => Column::query()->findOrFail($attributes['column_id'])->project_id,
            'number' => fn (array $attributes) => Project::query()->findOrFail($attributes['project_id'])->claimNextTaskNumber(),
            'title' => fake()->sentence(4),
            'description' => fake()->optional()->paragraph(),
            'priority' => Priority::None,
            'reporter_id' => User::factory(),
            'position' => 0,
            'recurrence' => Recurrence::None,
        ];
    }

    public function completed(): static
    {
        return $this->state(['completed_at' => now()]);
    }
}
