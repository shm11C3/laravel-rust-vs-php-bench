<?php

namespace Tests\Feature;

use App\Enums\Plan;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Organization;
use App\Models\Task;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class OrganizationTest extends TestCase
{
    #[Test]
    public function guests_cannot_reach_organizations(): void
    {
        $organization = Organization::factory()->create();

        $this->get('/organizations')->assertRedirect('/login');
        $this->get('/organizations/create')->assertRedirect('/login');
        $this->post('/organizations', ['name' => 'Acme'])->assertRedirect('/login');
        $this->get("/organizations/{$organization->id}")->assertRedirect('/login');
        $this->get("/organizations/{$organization->id}/edit")->assertRedirect('/login');
        $this->put("/organizations/{$organization->id}", ['name' => 'X', 'plan' => 'free'])->assertRedirect('/login');
        $this->delete("/organizations/{$organization->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_the_users_organizations_with_their_role(): void
    {
        $beta = Organization::factory()->create(['name' => 'Beta']);
        $alpha = Organization::factory()->create(['name' => 'Alpha']);
        Organization::factory()->create(['name' => 'Someone else']);
        $user = $this->memberOf($beta, Role::Guest);
        $alpha->memberships()->create(['user_id' => $user->id, 'role' => Role::Admin]);

        $this->actingAs($user)->get('/organizations')->assertInertia(fn (Assert $page) => $page
            ->component('Organizations/Index')
            ->has('organizations', 2)
            ->where('organizations.0.id', $alpha->id)
            ->where('organizations.0.role', 'admin')
            ->where('organizations.1.name', 'Beta')
            ->where('organizations.1.role', 'guest')
            ->has('organizations.0.slug'));
    }

    #[Test]
    public function create_page_renders(): void
    {
        $this->actingAs(User::factory()->create())
            ->get('/organizations/create')
            ->assertInertia(fn (Assert $page) => $page->component('Organizations/Create'));
    }

    #[Test]
    public function creating_an_organization_makes_the_creator_owner(): void
    {
        $user = User::factory()->create();

        $response = $this->actingAs($user)->post('/organizations', ['name' => 'Acme Inc.']);

        $organization = Organization::firstWhere('name', 'Acme Inc.');
        $response->assertRedirect("/organizations/{$organization->id}")
            ->assertSessionHas('success');
        $this->assertSame('acme-inc', $organization->slug);
        $this->assertSame(Plan::Free, $organization->plan);
        $this->assertSame(Role::Owner, $user->roleIn($organization));
    }

    #[Test]
    public function unverified_users_cannot_create_organizations(): void
    {
        $user = User::factory()->unverified()->create();

        $this->actingAs($user)->get('/organizations/create')->assertForbidden();
        $this->actingAs($user)->post('/organizations', ['name' => 'Acme'])->assertForbidden();

        $this->assertDatabaseCount('organizations', 0);
    }

    #[Test]
    public function duplicate_slugs_get_a_numeric_suffix(): void
    {
        $user = User::factory()->create();
        Organization::factory()->create(['slug' => 'acme']);
        Organization::factory()->create(['slug' => 'acme-2']);

        $this->actingAs($user)->post('/organizations', ['name' => 'ACME', 'plan' => 'team']);

        $organization = Organization::latest('id')->first();
        $this->assertSame('acme-3', $organization->slug);
        $this->assertSame(Plan::Team, $organization->plan);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $this->actingAs(User::factory()->create())
            ->from('/organizations/create')
            ->post('/organizations', ['name' => str_repeat('a', 101), 'plan' => 'enterprise'])
            ->assertRedirect('/organizations/create')
            ->assertSessionHasErrors(['name', 'plan']);

        $this->assertDatabaseCount('organizations', 0);
    }

    #[Test]
    public function show_renders_visible_projects_for_members(): void
    {
        $organization = Organization::factory()->create();
        $user = $this->memberOf($organization, Role::Guest);
        $this->memberOf($organization);

        $open = $this->projectIn($organization, ['name' => 'Open']);
        $this->projectIn($organization, ['name' => 'Secret', 'visibility' => Visibility::Private]);
        $this->projectIn($organization, ['name' => 'Old', 'archived_at' => now()]);
        $column = $open->columns()->first();
        Task::factory()->for($column)->count(2)->create();
        Task::factory()->for($column)->completed()->create();

        $this->actingAs($user)->get("/organizations/{$organization->id}")->assertInertia(fn (Assert $page) => $page
            ->component('Organizations/Show')
            ->where('organization.id', $organization->id)
            ->where('role', 'guest')
            ->where('members_count', 2)
            ->has('projects', 1)
            ->where('projects.0.name', 'Open')
            ->where('projects.0.open_tasks_count', 2));
    }

    #[Test]
    public function show_hides_other_organizations(): void
    {
        $organization = Organization::factory()->create();

        $this->actingAs(User::factory()->create())
            ->get("/organizations/{$organization->id}")
            ->assertNotFound();
    }

    #[Test]
    public function edit_requires_an_admin(): void
    {
        $organization = Organization::factory()->create();

        $this->actingAs($this->memberOf($organization))
            ->get("/organizations/{$organization->id}/edit")
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->get("/organizations/{$organization->id}/edit")
            ->assertNotFound();

        $this->actingAs($this->memberOf($organization, Role::Admin))
            ->get("/organizations/{$organization->id}/edit")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Organizations/Edit')
                ->where('organization.id', $organization->id));
    }

    #[Test]
    public function admins_can_update_the_organization_without_changing_the_slug(): void
    {
        $organization = Organization::factory()->create(['name' => 'Acme', 'slug' => 'acme']);

        $this->actingAs($this->memberOf($organization, Role::Admin))
            ->put("/organizations/{$organization->id}", ['name' => 'Acme Renamed', 'plan' => 'business'])
            ->assertRedirect("/organizations/{$organization->id}")
            ->assertSessionHas('success');

        $organization->refresh();
        $this->assertSame('Acme Renamed', $organization->name);
        $this->assertSame('acme', $organization->slug);
        $this->assertSame(Plan::Business, $organization->plan);
    }

    #[Test]
    public function update_is_denied_to_members_and_outsiders(): void
    {
        $organization = Organization::factory()->create();
        $payload = ['name' => 'Hijacked', 'plan' => 'free'];

        $this->actingAs($this->memberOf($organization))
            ->put("/organizations/{$organization->id}", $payload)
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->put("/organizations/{$organization->id}", $payload)
            ->assertNotFound();

        $this->assertNotSame('Hijacked', $organization->fresh()->name);
    }

    #[Test]
    public function update_validates_input(): void
    {
        $organization = Organization::factory()->create();

        $this->actingAs($this->memberOf($organization, Role::Owner))
            ->from("/organizations/{$organization->id}/edit")
            ->put("/organizations/{$organization->id}", ['name' => ''])
            ->assertRedirect("/organizations/{$organization->id}/edit")
            ->assertSessionHasErrors(['name', 'plan']);
    }

    #[Test]
    public function only_owners_can_delete_an_organization(): void
    {
        $organization = Organization::factory()->create();
        $this->projectIn($organization);

        $this->actingAs($this->memberOf($organization, Role::Admin))
            ->delete("/organizations/{$organization->id}")
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->delete("/organizations/{$organization->id}")
            ->assertNotFound();

        $this->actingAs($this->memberOf($organization, Role::Owner))
            ->delete("/organizations/{$organization->id}")
            ->assertRedirect('/organizations')
            ->assertSessionHas('success');

        $this->assertModelMissing($organization);
        $this->assertDatabaseCount('projects', 0);
    }
}
