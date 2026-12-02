<?php

namespace Tests\Feature;

use App\Enums\Plan;
use App\Enums\Role;
use App\Mail\InvitationMail;
use App\Models\Invitation;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Mail;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class PlanLimitTest extends TestCase
{
    private Organization $organization;

    private User $owner;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        Event::fake();
        $this->organization = Organization::factory()->create(['plan' => Plan::Free]);
        $this->owner = $this->memberOf($this->organization, Role::Owner);
    }

    #[Test]
    public function the_organization_page_shows_usage(): void
    {
        $this->projectIn($this->organization);
        $this->projectIn($this->organization, ['archived_at' => now()]);
        $this->memberOf($this->organization);
        Invitation::factory()->for($this->organization)->create();
        Invitation::factory()->for($this->organization)->create(['expires_at' => now()->subDay()]);
        Invitation::factory()->for($this->organization)->create(['accepted_at' => now()]);

        $this->actingAs($this->owner)
            ->get("/organizations/{$this->organization->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->where('usage', ['projects' => 1, 'projects_limit' => 3, 'members' => 3, 'members_limit' => 5]));

        $this->organization->update(['plan' => Plan::Business]);

        $this->actingAs($this->owner)
            ->get("/organizations/{$this->organization->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->where('usage', ['projects' => 1, 'projects_limit' => null, 'members' => 3, 'members_limit' => null]));
    }

    #[Test]
    public function creating_a_project_over_the_limit_is_refused(): void
    {
        Project::factory()->for($this->organization)->count(2)->create();
        $this->projectIn($this->organization, ['archived_at' => now()]);
        $payload = ['key' => 'NEW', 'name' => 'New', 'visibility' => 'organization'];

        $this->actingAs($this->owner)
            ->post("/organizations/{$this->organization->id}/projects", $payload)
            ->assertSessionHasNoErrors();

        $this->actingAs($this->owner)
            ->from("/organizations/{$this->organization->id}/projects/create")
            ->post("/organizations/{$this->organization->id}/projects", [...$payload, 'key' => 'MORE'])
            ->assertRedirect("/organizations/{$this->organization->id}/projects/create")
            ->assertSessionHasErrors('plan');

        $this->assertSame(0, Project::query()->where('key', 'MORE')->count());

        $this->organization->update(['plan' => Plan::Team]);
        $this->actingAs($this->owner)
            ->post("/organizations/{$this->organization->id}/projects", [...$payload, 'key' => 'MORE'])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function restoring_a_project_over_the_limit_is_refused(): void
    {
        Project::factory()->for($this->organization)->count(3)->create();
        $archived = $this->projectIn($this->organization, ['archived_at' => now()]);

        $this->actingAs($this->owner)
            ->from("/projects/{$archived->id}")
            ->delete("/projects/{$archived->id}/archive")
            ->assertRedirect("/projects/{$archived->id}")
            ->assertSessionHasErrors('plan');

        $this->assertNotNull($archived->fresh()->archived_at);

        Project::query()->whereKeyNot($archived->id)->first()->update(['archived_at' => now()]);

        $this->actingAs($this->owner)->delete("/projects/{$archived->id}/archive")->assertSessionHasNoErrors();
        $this->assertNull($archived->fresh()->archived_at);
    }

    #[Test]
    public function restoring_an_active_project_is_always_allowed(): void
    {
        $projects = Project::factory()->for($this->organization)->count(3)->create();

        $this->actingAs($this->owner)
            ->delete("/projects/{$projects->first()->id}/archive")
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function inviting_over_the_member_limit_is_refused(): void
    {
        $this->memberOf($this->organization);
        $this->memberOf($this->organization);
        Invitation::factory()->for($this->organization)->create(['email' => 'pending@example.com']);
        Invitation::factory()->for($this->organization)->create(['email' => 'last@example.com']);

        $this->actingAs($this->owner)
            ->post("/organizations/{$this->organization->id}/invitations", ['email' => 'new@example.com', 'role' => 'member'])
            ->assertSessionHasErrors('plan');

        Mail::assertNothingSent();

        $this->actingAs($this->owner)
            ->post("/organizations/{$this->organization->id}/invitations", ['email' => 'PENDING@example.com', 'role' => 'admin'])
            ->assertSessionHasNoErrors();

        Mail::assertSent(InvitationMail::class);
    }

    #[Test]
    public function accepting_over_the_member_limit_is_refused(): void
    {
        $invitee = User::factory()->create(['email' => 'invitee@example.com']);
        $invitation = Invitation::factory()->for($this->organization)->create(['email' => 'invitee@example.com']);
        $this->memberOf($this->organization);
        $this->memberOf($this->organization);
        $this->memberOf($this->organization);

        $this->actingAs($invitee)
            ->post('/invitation-acceptances', ['token' => $invitation->token])
            ->assertSessionHasNoErrors();

        $late = User::factory()->create(['email' => 'late@example.com']);
        $lateInvitation = Invitation::factory()->for($this->organization)->create(['email' => 'late@example.com']);

        $this->actingAs($late)
            ->post('/invitation-acceptances', ['token' => $lateInvitation->token])
            ->assertSessionHasErrors('token');

        $this->assertFalse($this->organization->hasMember($late));
    }
}
