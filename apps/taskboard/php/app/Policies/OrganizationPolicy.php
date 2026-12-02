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

    /**
     * Creating an organization needs a verified email address.
     */
    public function create(User $user): Response
    {
        return $user->hasVerifiedEmail() ? Response::allow() : Response::deny('Verify your email address first.');
    }

    public function update(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Admin);
    }

    public function viewAuditLogs(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Admin);
    }

    public function viewReports(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Admin);
    }

    public function delete(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization, Role::Owner);
    }
}
