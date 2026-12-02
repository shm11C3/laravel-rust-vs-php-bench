<?php

namespace App\Policies;

use App\Enums\Role;
use App\Models\AutomationRule;
use App\Models\Organization;
use App\Models\User;
use App\Policies\Concerns\ChecksMembership;
use Illuminate\Auth\Access\Response;

class AutomationRulePolicy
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

    public function update(User $user, AutomationRule $automationRule): Response
    {
        return $this->requireRole($user, $automationRule->organization_id, Role::Admin);
    }

    public function delete(User $user, AutomationRule $automationRule): Response
    {
        return $this->requireRole($user, $automationRule->organization_id, Role::Admin);
    }
}
