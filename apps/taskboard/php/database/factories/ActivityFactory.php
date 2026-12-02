<?php

namespace Database\Factories;

use App\Enums\ActivityKind;
use App\Models\Activity;
use App\Models\Project;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<Activity>
 */
class ActivityFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'project_id' => Project::factory(),
            'organization_id' => fn (array $attributes) => Project::query()->findOrFail($attributes['project_id'])->organization_id,
            'task_id' => null,
            'user_id' => User::factory(),
            'kind' => ActivityKind::TaskCreated,
            'properties' => [],
        ];
    }
}
