<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\ProjectMember;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class MembershipTest extends TestCase
{
    private Organization $organization;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $membership = Membership::factory()->for($this->organization)->create();

        $this->get("/organizations/{$this->organization->id}/memberships")->assertRedirect('/login');
        $this->put("/memberships/{$membership->id}", ['role' => 'admin'])->assertRedirect('/login');
        $this->delete("/memberships/{$membership->id}")->assertRedirect('/login');
    }

    #[Test]
    public function members_can_list_memberships(): void
    {
        $owner = $this->memberOf($this->organization, Role::Owner);
        $guest = $this->memberOf($this->organization, Role::Guest);

        $this->actingAs($guest)
            ->get("/organizations/{$this->organization->id}/memberships")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Memberships/Index')
                ->where('organization.id', $this->organization->id)
                ->where('can_manage', false)
                ->has('memberships', 2)
                ->has('memberships.0', fn (Assert $membership) => $membership
                    ->where('role', 'owner')
                    ->where('user', ['id' => $owner->id, 'name' => $owner->name, 'email' => $owner->email])
                    ->hasAll(['id', 'created_at'])));

        $this->actingAs($owner)
            ->get("/organizations/{$this->organization->id}/memberships")
            ->assertInertia(fn (Assert $page) => $page->where('can_manage', true));
    }

    #[Test]
    public function outsiders_cannot_list_memberships(): void
    {
        $this->actingAs(User::factory()->create())
            ->get("/organizations/{$this->organization->id}/memberships")
            ->assertNotFound();
    }

    #[Test]
    public function admins_can_change_a_members_role(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $membership = Membership::factory()->for($this->organization)->create();

        $this->actingAs($admin)
            ->put("/memberships/{$membership->id}", ['role' => 'guest'])
            ->assertRedirect("/organizations/{$this->organization->id}/memberships")
            ->assertSessionHas('success');

        $this->assertSame(Role::Guest, $membership->fresh()->role);
    }

    #[Test]
    public function members_cannot_change_roles(): void
    {
        $membership = Membership::factory()->for($this->organization)->create();

        $this->actingAs($this->memberOf($this->organization))
            ->put("/memberships/{$membership->id}", ['role' => 'admin'])
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->put("/memberships/{$membership->id}", ['role' => 'admin'])
            ->assertNotFound();
    }

    #[Test]
    public function only_owners_can_grant_or_revoke_ownership(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $member = Membership::factory()->for($this->organization)->create();
        $owner = Membership::factory()->for($this->organization)->role(Role::Owner)->create();

        $this->actingAs($admin)->put("/memberships/{$member->id}", ['role' => 'owner'])->assertForbidden();
        $this->actingAs($admin)->put("/memberships/{$owner->id}", ['role' => 'member'])->assertForbidden();

        $this->actingAs($owner->user)
            ->put("/memberships/{$member->id}", ['role' => 'owner'])
            ->assertRedirect("/organizations/{$this->organization->id}/memberships");

        $this->assertSame(Role::Owner, $member->fresh()->role);
    }

    #[Test]
    public function the_last_owner_cannot_be_demoted(): void
    {
        $owner = Membership::factory()->for($this->organization)->role(Role::Owner)->create();

        $this->actingAs($owner->user)
            ->from("/organizations/{$this->organization->id}/memberships")
            ->put("/memberships/{$owner->id}", ['role' => 'admin'])
            ->assertRedirect("/organizations/{$this->organization->id}/memberships")
            ->assertSessionHasErrors('role');

        $this->assertSame(Role::Owner, $owner->fresh()->role);
    }

    #[Test]
    public function an_owner_can_step_down_when_another_owner_remains(): void
    {
        $owner = Membership::factory()->for($this->organization)->role(Role::Owner)->create();
        Membership::factory()->for($this->organization)->role(Role::Owner)->create();

        $this->actingAs($owner->user)
            ->put("/memberships/{$owner->id}", ['role' => 'admin'])
            ->assertSessionHasNoErrors();

        $this->assertSame(Role::Admin, $owner->fresh()->role);
    }

    #[Test]
    public function update_validates_the_role(): void
    {
        $membership = Membership::factory()->for($this->organization)->create();

        $this->actingAs($this->memberOf($this->organization, Role::Owner))
            ->from("/organizations/{$this->organization->id}/memberships")
            ->put("/memberships/{$membership->id}", ['role' => 'superuser'])
            ->assertSessionHasErrors('role');
    }

    #[Test]
    public function admins_can_remove_members_and_their_project_access(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $membership = Membership::factory()->for($this->organization)->create();
        $project = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $elsewhere = ProjectMember::factory()->for($membership->user)->create();
        ProjectMember::factory()->for($project)->for($membership->user)->create();

        $this->actingAs($admin)
            ->delete("/memberships/{$membership->id}")
            ->assertRedirect("/organizations/{$this->organization->id}/memberships")
            ->assertSessionHas('success');

        $this->assertModelMissing($membership);
        $this->assertDatabaseMissing('project_members', ['project_id' => $project->id]);
        $this->assertModelExists($elsewhere);
    }

    #[Test]
    public function anyone_can_leave_an_organization(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest);
        $membership = $guest->memberships()->first();

        $this->actingAs($guest)
            ->delete("/memberships/{$membership->id}")
            ->assertRedirect('/organizations');

        $this->assertModelMissing($membership);
    }

    #[Test]
    public function members_cannot_remove_others(): void
    {
        $membership = Membership::factory()->for($this->organization)->create();

        $this->actingAs($this->memberOf($this->organization))
            ->delete("/memberships/{$membership->id}")
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->delete("/memberships/{$membership->id}")
            ->assertNotFound();

        $this->assertModelExists($membership);
    }

    #[Test]
    public function only_owners_can_remove_owners(): void
    {
        $owner = Membership::factory()->for($this->organization)->role(Role::Owner)->create();
        Membership::factory()->for($this->organization)->role(Role::Owner)->create();

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->delete("/memberships/{$owner->id}")
            ->assertForbidden();

        $this->assertModelExists($owner);
    }

    #[Test]
    public function the_last_owner_cannot_leave(): void
    {
        $owner = Membership::factory()->for($this->organization)->role(Role::Owner)->create();

        $this->actingAs($owner->user)
            ->from("/organizations/{$this->organization->id}/memberships")
            ->delete("/memberships/{$owner->id}")
            ->assertRedirect("/organizations/{$this->organization->id}/memberships")
            ->assertSessionHasErrors('membership');

        $this->assertModelExists($owner);
    }
}
