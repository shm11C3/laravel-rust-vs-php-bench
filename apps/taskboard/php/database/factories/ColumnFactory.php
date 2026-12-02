<?php

namespace Database\Factories;

use App\Models\Column;
use App\Models\Project;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<Column>
 */
class ColumnFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'project_id' => Project::factory(),
            'name' => fake()->word(),
            'position' => 0,
            'wip_limit' => null,
            'is_done' => false,
        ];
    }

    public function done(): static
    {
        return $this->state(['is_done' => true]);
    }
}
