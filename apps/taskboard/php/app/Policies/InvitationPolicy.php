<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Invitation;
use App\Models\Organization;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class InvitationPolicy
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

    /**
     * Joining an organization needs a verified email address.
     */
    public function accept(User $user): Response
    {
        return $user->hasVerifiedEmail() ? Response::allow() : Response::deny('Verify your email address first.');
    }

    public function delete(User $user, Invitation $invitation): Response
    {
        return $this->requireRole($user, $invitation->organization_id, Role::Admin);
    }
}
