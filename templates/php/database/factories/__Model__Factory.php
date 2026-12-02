<?php

namespace Database\Factories;

use App\Models\__Model__;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<__Model__>
 */
class __Model__Factory extends Factory
{
    public function definition(): array
    {
        return [
            'user_id' => User::factory(),
            'title' => fake()->sentence(),
            'body' => fake()->paragraph(),
        ];
    }
}
