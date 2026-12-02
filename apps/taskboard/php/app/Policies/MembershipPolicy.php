<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class MembershipPolicy
{
    use ChecksMembership;

    public function viewAny(User $user, Organization $organization): Response
    {
        return $this->requireRole($user, $organization);
    }

    /**
     * Granting or taking away ownership is reserved for owners.
     */
    public function update(User $user, Membership $membership, ?Role $newRole = null): Response
    {
        $touchesOwnership = $membership->role === Role::Owner || $newRole === Role::Owner;

        return $this->requireRole($user, $membership->organization_id, $touchesOwnership ? Role::Owner : Role::Admin);
    }

    public function delete(User $user, Membership $membership): Response
    {
        if ($membership->user_id === $user->id) {
            return Response::allow();
        }

        return $this->requireRole($user, $membership->organization_id, $membership->role === Role::Owner ? Role::Owner : Role::Admin);
    }
}
