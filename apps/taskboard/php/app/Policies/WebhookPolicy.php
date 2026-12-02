<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\User;
use App\Models\Webhook;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class WebhookPolicy
{
    use ChecksMembership;

    public function viewAny(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Admin);
    }

    public function create(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Admin);
    }

    public function update(User $user, Webhook $webhook): Response
    {
        return $this->requireRole($user, $webhook->organization_id, Role::Admin);
    }

    public function delete(User $user, Webhook $webhook): Response
    {
        return $this->requireRole($user, $webhook->organization_id, Role::Admin);
    }
}
