<?php

namespace Tests\Feature\Api;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Label;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ProjectApiTest extends TestCase
{
    private Organization $organization;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->member = $this->memberOf($this->organization);
    }

    #[Test]
    public function unauthenticated_requests_are_rejected(): void
    {
        $project = $this->projectIn($this->organization);

        $this->getJson('/api/v1/projects')->assertUnauthorized();
        $this->getJson("/api/v1/projects/{$project->id}")->assertUnauthorized();
    }

    #[Test]
    public function index_lists_visible_unarchived_projects_of_every_organization(): void
    {
        $other = Organization::factory()->create();
        Membership::factory()->for($other)->for($this->member)->role(Role::Guest)->create();
        $first = Project::factory()->for($other)->create();
        $mine = $this->projectIn($this->organization, ['name' => 'Web']);
        $elsewhere = Project::factory()->for($other)->create(['name' => 'Ops']);
        $this->projectIn($this->organization, ['archived_at' => now()]);
        $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $this->projectIn(Organization::factory()->create());

        $this->withApiToken($this->member, ['read'])
            ->getJson('/api/v1/projects')
            ->assertOk()
            ->assertJsonPath('total', 3)
            ->assertJsonPath('per_page', 25)
            ->assertJsonPath('current_page', 1)
            ->assertJsonPath('data.0.id', $first->id)
            ->assertJsonPath('data.1.id', $mine->id)
            ->assertJsonPath('data.1.name', 'Web')
            ->assertJsonPath('data.2.id', $elsewhere->id)
            ->assertJsonStructure(['data', 'current_page', 'last_page', 'per_page', 'total', 'links']);
    }

    #[Test]
    public function index_pages_by_twenty_five(): void
    {
        Project::factory()->for($this->organization)->count(26)->create();

        $this->withApiToken($this->member)
            ->getJson('/api/v1/projects?page=2')
            ->assertOk()
            ->assertJsonCount(1, 'data')
            ->assertJsonPath('last_page', 2);
    }

    #[Test]
    public function show_includes_columns_and_labels(): void
    {
        $project = $this->projectIn($this->organization, ['key' => 'WEB', 'archived_at' => now()]);
        $label = Label::factory()->for($project)->create(['name' => 'bug', 'color' => '#ff0000']);

        $this->withApiToken($this->member)
            ->getJson("/api/v1/projects/{$project->id}")
            ->assertOk()
            ->assertJsonPath('data.id', $project->id)
            ->assertJsonPath('data.key', 'WEB')
            ->assertJsonPath('data.columns.0.name', 'To Do')
            ->assertJsonPath('data.columns.2.is_done', true)
            ->assertJsonCount(3, 'data.columns')
            ->assertJsonPath('data.labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']]);
    }

    #[Test]
    public function hidden_projects_are_not_found(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $foreign = $this->projectIn(Organization::factory()->create());

        $this->withApiToken($this->member);
        $this->getJson("/api/v1/projects/{$private->id}")->assertNotFound();
        $this->getJson("/api/v1/projects/{$foreign->id}")->assertNotFound();
        $this->getJson('/api/v1/projects/999999')->assertNotFound()->assertJsonStructure(['message']);
    }
}
