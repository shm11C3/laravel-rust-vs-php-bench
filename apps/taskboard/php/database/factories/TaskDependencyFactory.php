<?php

namespace Database\Factories;

use App\Models\Task;
use App\Models\TaskDependency;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<TaskDependency>
 */
class TaskDependencyFactory extends Factory
{
    /**
     * The blocker defaults to a new task in the same column as the blocked task.
     *
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'task_id' => Task::factory(),
            'blocked_by_id' => fn (array $attributes) => Task::factory()->create([
                'column_id' => Task::query()->findOrFail($attributes['task_id'])->column_id,
            ]),
        ];
    }
}
