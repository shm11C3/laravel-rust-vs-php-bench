<?php

namespace Database\Factories;

use App\Models\AuditLog;
use App\Models\Organization;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<AuditLog>
 */
class AuditLogFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'organization_id' => Organization::factory(),
            'user_id' => User::factory(),
            'action' => 'organization.updated',
            'subject_type' => 'organization',
            'subject_id' => fn (array $attributes) => $attributes['organization_id'],
            'changes' => ['name' => ['Before', 'After']],
            'ip_address' => '127.0.0.1',
        ];
    }
}
