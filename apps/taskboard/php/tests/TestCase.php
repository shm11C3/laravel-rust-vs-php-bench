<?php

namespace Tests;

use App\Enums\Role;
use App\Models\ApiToken;
use App\Models\Column;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;

abstract class TestCase extends BaseTestCase
{
    use RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();

        $this->withoutVite();
    }

    protected function memberOf(Organization $organization, Role $role = Role::Member, array $attributes = []): User
    {
        $user = User::factory()->create($attributes);

        Membership::factory()->for($organization)->for($user)->role($role)->create();

        return $user;
    }

    /**
     * A task at the end of the given column (the project's first column by default).
     */
    protected function taskIn(Project $project, array $attributes = [], ?Column $column = null): Task
    {
        $column ??= $project->columns()->firstOrFail();

        return Task::factory()->for($column)->create([
            'position' => $column->nextTaskPosition(),
            ...$attributes,
        ]);
    }

    protected function projectIn(Organization $organization, array $attributes = []): Project
    {
        return Project::factory()->for($organization)->withDefaultColumns()->create($attributes);
    }

    /**
     * Sends the following requests with a new API token of the user.
     *
     * @param  list<string>  $abilities
     */
    protected function withApiToken(User $user, array $abilities = ['read', 'write']): static
    {
        $plainText = ApiToken::generatePlainText();

        ApiToken::factory()->for($user)->plainText($plainText)->abilities($abilities)->create();

        return $this->withBearer($plainText);
    }

    /**
     * The request guard caches its user, so it is forgotten whenever the token changes.
     */
    protected function withBearer(string $plainText): static
    {
        $this->app['auth']->forgetGuards();

        return $this->withToken($plainText);
    }
}
