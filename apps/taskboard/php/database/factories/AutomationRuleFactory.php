<?php

namespace Database\Factories;

use App\Enums\AutomationTrigger;
use App\Models\AutomationRule;
use App\Models\Project;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<AutomationRule>
 */
class AutomationRuleFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'project_id' => Project::factory(),
            'organization_id' => fn (array $attributes) => Project::query()->findOrFail($attributes['project_id'])->organization_id,
            'name' => fake()->sentence(3),
            'trigger' => AutomationTrigger::TaskCreated,
            'conditions' => [],
            'actions' => [['type' => 'set_priority', 'value' => 'high']],
            'enabled' => true,
        ];
    }
}
