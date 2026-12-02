<?php

namespace Database\Factories;

use App\Enums\CustomFieldKind;
use App\Models\CustomField;
use App\Models\Project;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<CustomField>
 */
class CustomFieldFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'project_id' => Project::factory(),
            'name' => fake()->unique()->word(),
            'kind' => CustomFieldKind::Text,
            'options' => null,
            'required' => false,
            'position' => 0,
        ];
    }

    /**
     * @param  list<string>  $options
     */
    public function select(array $options = ['Small', 'Medium', 'Large']): static
    {
        return $this->state(fn () => ['kind' => CustomFieldKind::Select, 'options' => $options]);
    }

    public function kind(CustomFieldKind $kind): static
    {
        return $this->state(fn () => ['kind' => $kind]);
    }

    public function required(): static
    {
        return $this->state(fn () => ['required' => true]);
    }
}
