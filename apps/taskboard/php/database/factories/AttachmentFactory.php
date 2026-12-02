<?php

namespace Database\Factories;

use App\Models\Attachment;
use App\Models\Task;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/**
 * @extends Factory<Attachment>
 */
class AttachmentFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'task_id' => Task::factory(),
            'user_id' => User::factory(),
            'filename' => $filename = fake()->word().'.txt',
            'path' => fn (array $attributes) => 'attachments/'.$attributes['task_id'].'/'.Str::random(16).'-'.$filename,
            'mime' => 'text/plain',
            'size' => fake()->numberBetween(1, 10_000),
        ];
    }
}
