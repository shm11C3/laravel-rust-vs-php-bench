<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Mail\InvitationMail;
use App\Models\Invitation;
use App\Models\Organization;
use App\Models\User;
use Illuminate\Support\Facades\Mail;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class InvitationTest extends TestCase
{
    private Organization $organization;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        Mail::fake();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->create();

        $this->get("/organizations/{$this->organization->id}/invitations")->assertRedirect('/login');
        $this->post("/organizations/{$this->organization->id}/invitations", ['email' => 'a@example.com', 'role' => 'member'])->assertRedirect('/login');
        $this->delete("/invitations/{$invitation->id}")->assertRedirect('/login');
        $this->get("/invitations/{$invitation->token}")->assertRedirect('/login');
    }

    #[Test]
    public function admins_see_pending_invitations_only(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $pending = Invitation::factory()->for($this->organization)->for($admin, 'inviter')->create(['role' => Role::Guest]);
        Invitation::factory()->for($this->organization)->expired()->create();
        Invitation::factory()->for($this->organization)->accepted()->create();
        Invitation::factory()->create();

        $this->actingAs($admin)
            ->get("/organizations/{$this->organization->id}/invitations")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Invitations/Index')
                ->where('organization.id', $this->organization->id)
                ->has('invitations', 1)
                ->has('invitations.0', fn (Assert $invitation) => $invitation
                    ->where('id', $pending->id)
                    ->where('email', $pending->email)
                    ->where('role', 'guest')
                    ->where('inviter', ['id' => $admin->id, 'name' => $admin->name])
                    ->has('expires_at')
                    ->missing('token')));
    }

    #[Test]
    public function members_cannot_see_invitations(): void
    {
        $this->actingAs($this->memberOf($this->organization))
            ->get("/organizations/{$this->organization->id}/invitations")
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->get("/organizations/{$this->organization->id}/invitations")
            ->assertNotFound();
    }

    #[Test]
    public function admins_can_invite_by_email(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);

        $this->actingAs($admin)
            ->post("/organizations/{$this->organization->id}/invitations", ['email' => 'new@example.com', 'role' => 'member'])
            ->assertRedirect("/organizations/{$this->organization->id}/invitations")
            ->assertSessionHas('success');

        $invitation = Invitation::sole();
        $this->assertSame('new@example.com', $invitation->email);
        $this->assertSame(Role::Member, $invitation->role);
        $this->assertSame($admin->id, $invitation->invited_by_id);
        $this->assertSame(40, strlen($invitation->token));
        $this->assertTrue($invitation->expires_at->between(now()->addDays(7)->subMinute(), now()->addDays(7)->addMinute()));

        Mail::assertSent(InvitationMail::class, fn (InvitationMail $mail) => $mail->hasTo('new@example.com')
            && $mail->invitation->is($invitation));
    }

    #[Test]
    public function inviting_the_same_email_replaces_the_pending_invitation(): void
    {
        $old = Invitation::factory()->for($this->organization)->create(['email' => 'new@example.com']);
        $accepted = Invitation::factory()->for($this->organization)->accepted()->create(['email' => 'new@example.com']);

        $this->actingAs($this->memberOf($this->organization, Role::Owner))
            ->post("/organizations/{$this->organization->id}/invitations", ['email' => 'NEW@example.com', 'role' => 'guest']);

        $this->assertModelMissing($old);
        $this->assertModelExists($accepted);
        $this->assertSame(2, $this->organization->invitations()->count());
    }

    #[Test]
    public function existing_members_cannot_be_invited(): void
    {
        $this->memberOf($this->organization, attributes: ['email' => 'member@example.com']);

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->from("/organizations/{$this->organization->id}/invitations")
            ->post("/organizations/{$this->organization->id}/invitations", ['email' => 'Member@Example.com', 'role' => 'member'])
            ->assertRedirect("/organizations/{$this->organization->id}/invitations")
            ->assertSessionHasErrors('email');

        Mail::assertNothingSent();
    }

    #[Test]
    public function store_validates_input(): void
    {
        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->from("/organizations/{$this->organization->id}/invitations")
            ->post("/organizations/{$this->organization->id}/invitations", ['email' => 'nope', 'role' => 'owner'])
            ->assertSessionHasErrors(['email', 'role']);

        $this->assertDatabaseCount('invitations', 0);
    }

    #[Test]
    public function members_cannot_invite(): void
    {
        $payload = ['email' => 'new@example.com', 'role' => 'member'];

        $this->actingAs($this->memberOf($this->organization))
            ->post("/organizations/{$this->organization->id}/invitations", $payload)
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->post("/organizations/{$this->organization->id}/invitations", $payload)
            ->assertNotFound();

        Mail::assertNothingSent();
    }

    #[Test]
    public function admins_can_revoke_an_invitation(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->create();

        $this->actingAs($this->memberOf($this->organization))
            ->delete("/invitations/{$invitation->id}")
            ->assertForbidden();

        $this->actingAs(User::factory()->create())
            ->delete("/invitations/{$invitation->id}")
            ->assertNotFound();

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->delete("/invitations/{$invitation->id}")
            ->assertRedirect("/organizations/{$this->organization->id}/invitations")
            ->assertSessionHas('success');

        $this->assertModelMissing($invitation);
    }

    #[Test]
    public function the_invitation_page_is_found_by_token(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->create(['role' => Role::Admin]);

        $this->actingAs(User::factory()->create())
            ->get("/invitations/{$invitation->token}")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Invitations/Show')
                ->where('invitation.email', $invitation->email)
                ->where('invitation.role', 'admin')
                ->where('invitation.organization', ['id' => $this->organization->id, 'name' => $this->organization->name])
                ->has('invitation.expires_at'));
    }

    #[Test]
    public function an_unknown_token_is_not_found(): void
    {
        $this->actingAs(User::factory()->create())
            ->get('/invitations/'.str_repeat('x', 40))
            ->assertNotFound();
    }
}
