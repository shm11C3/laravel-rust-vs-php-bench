<?php

namespace Database\Factories;

use App\Enums\Priority;
use App\Models\Project;
use App\Models\TaskTemplate;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<TaskTemplate>
 */
class TaskTemplateFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'project_id' => Project::factory(),
            'name' => fake()->unique()->words(2, true),
            'title' => fake()->sentence(4),
            'description' => fake()->optional()->paragraph(),
            'priority' => Priority::None,
            'estimate_minutes' => null,
            'label_ids' => [],
            'checklist' => [],
        ];
    }
}
