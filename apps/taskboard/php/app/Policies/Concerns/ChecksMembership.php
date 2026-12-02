<?php

namespace App\Policies\Concerns;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Auth\Access\Response;

/**
 * Shared role checks. Outsiders get a 404 so records of other organizations
 * (and private projects the user can't see) stay hidden; members whose role
 * is too low get a 403; writes to an archived project get a 403.
 */
trait ChecksMembership
{
    protected function requireRole(User $user, Organization|int $organization, Role $minimum = Role::Guest): Response
    {
        $role = $user->roleIn($organization);

        if ($role === null) {
            return Response::denyAsNotFound();
        }

        return $this->allowIf($role->atLeast($minimum));
    }

    protected function requireProjectRole(User $user, Project $project, Role $minimum = Role::Guest, bool $writes = false): Response
    {
        return $this->inspectProject($user, $project, $writes, fn (Role $role): bool => $role->atLeast($minimum));
    }

    /**
     * Managing a project (settings, members, columns) is for organization admins and the project lead.
     */
    protected function requireProjectManager(User $user, Project $project, bool $writes = true): Response
    {
        return $this->inspectProject(
            $user,
            $project,
            $writes,
            fn (Role $role): bool => $role->atLeast(Role::Admin) || $project->isLedBy($user),
        );
    }

    /**
     * @param  callable(Role): bool  $permits  decides once the user is known to see the project
     */
    protected function inspectProject(User $user, Project $project, bool $writes, callable $permits): Response
    {
        $role = $user->roleIn($project->organization_id);

        if ($role === null || ! $this->canSeeProject($user, $project, $role)) {
            return Response::denyAsNotFound();
        }

        if ($writes && $project->isArchived()) {
            return Response::deny('This project is archived.');
        }

        return $this->allowIf($permits($role));
    }

    private function canSeeProject(User $user, Project $project, Role $role): bool
    {
        return ! $project->isPrivate()
            || $role->atLeast(Role::Admin)
            || $project->hasMember($user);
    }

    private function allowIf(bool $condition): Response
    {
        return $condition ? Response::allow() : Response::deny();
    }
}
