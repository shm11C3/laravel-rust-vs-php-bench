<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class OrganizationPolicy
{
    use ChecksMembership;

    public function view(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization);
    }

    public function update(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Admin);
    }

    public function delete(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Owner);
    }
}
