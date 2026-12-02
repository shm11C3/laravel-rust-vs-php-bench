<?php

namespace Database\Factories;

use App\Enums\Visibility;
use App\Models\Organization;
use App\Models\Project;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<Project>
 */
class ProjectFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'organization_id' => Organization::factory(),
            'key' => strtoupper(fake()->unique()->lexify('????')),
            'name' => fake()->catchPhrase(),
            'description' => fake()->optional()->paragraph(),
            'visibility' => Visibility::Organization,
            'next_task_number' => 1,
        ];
    }

    public function private(): static
    {
        return $this->state(['visibility' => Visibility::Private]);
    }

    public function archived(): static
    {
        return $this->state(['archived_at' => now()]);
    }

    public function withDefaultColumns(): static
    {
        return $this->afterCreating(fn (Project $project) => $project->columns()->createMany(Project::DEFAULT_COLUMNS));
    }
}
