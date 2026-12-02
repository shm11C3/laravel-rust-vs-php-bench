<?php

namespace Database\Factories;

use App\Models\ApiToken;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<ApiToken>
 */
class ApiTokenFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'user_id' => User::factory(),
            'name' => fake()->words(2, true),
            'token_hash' => ApiToken::hash(ApiToken::generatePlainText()),
            'abilities' => ['read', 'write'],
        ];
    }

    /**
     * Stores the hash of the given plain text token.
     */
    public function plainText(string $plainText): static
    {
        return $this->state(['token_hash' => ApiToken::hash($plainText)]);
    }

    /**
     * @param  list<string>  $abilities
     */
    public function abilities(array $abilities): static
    {
        return $this->state(['abilities' => $abilities]);
    }
}
