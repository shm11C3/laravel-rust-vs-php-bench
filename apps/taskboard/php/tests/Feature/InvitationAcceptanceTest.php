<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Events\MemberJoined;
use App\Models\Invitation;
use App\Models\Organization;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class InvitationAcceptanceTest extends TestCase
{
    private Organization $organization;

    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        Event::fake([MemberJoined::class]);
        $this->organization = Organization::factory()->create();
        $this->user = User::factory()->create(['email' => 'invitee@example.com']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->post('/invitation-acceptances', ['token' => 'whatever'])->assertRedirect('/login');
    }

    #[Test]
    public function accepting_joins_the_organization(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->create([
            'email' => 'Invitee@Example.com',
            'role' => Role::Admin,
        ]);

        $this->actingAs($this->user)
            ->post('/invitation-acceptances', ['token' => $invitation->token])
            ->assertRedirect("/organizations/{$this->organization->id}")
            ->assertSessionHas('success');

        $this->assertSame(Role::Admin, $this->user->roleIn($this->organization));
        $this->assertNotNull($invitation->fresh()->accepted_at);

        Event::assertDispatched(MemberJoined::class, fn (MemberJoined $event) => $event->membership->user_id === $this->user->id
            && $event->membership->organization_id === $this->organization->id);
    }

    #[Test]
    public function unverified_users_cannot_accept_invitations(): void
    {
        $user = User::factory()->unverified()->create(['email' => 'new@example.com']);
        $invitation = Invitation::factory()->for($this->organization)->create(['email' => 'new@example.com']);

        $this->actingAs($user)
            ->post('/invitation-acceptances', ['token' => $invitation->token])
            ->assertForbidden();

        $this->assertNull($user->roleIn($this->organization));
        $this->assertNull($invitation->fresh()->accepted_at);
    }

    #[Test]
    public function the_token_is_required(): void
    {
        $this->actingAs($this->user)
            ->from('/dashboard')
            ->post('/invitation-acceptances', [])
            ->assertRedirect('/dashboard')
            ->assertSessionHasErrors('token');
    }

    #[Test]
    public function an_unknown_token_is_rejected(): void
    {
        $this->assertTokenRejected(str_repeat('x', 40));
    }

    #[Test]
    public function an_expired_invitation_is_rejected(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->expired()->create(['email' => $this->user->email]);

        $this->assertTokenRejected($invitation->token);
    }

    #[Test]
    public function an_accepted_invitation_is_rejected(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->accepted()->create(['email' => $this->user->email]);

        $this->assertTokenRejected($invitation->token);
    }

    #[Test]
    public function an_invitation_for_another_email_is_rejected(): void
    {
        $invitation = Invitation::factory()->for($this->organization)->create(['email' => 'someone@example.com']);

        $this->assertTokenRejected($invitation->token);
    }

    #[Test]
    public function existing_members_are_rejected(): void
    {
        $this->organization->memberships()->create(['user_id' => $this->user->id, 'role' => Role::Guest]);
        $invitation = Invitation::factory()->for($this->organization)->create(['email' => $this->user->email]);

        $this->assertTokenRejected($invitation->token);
        $this->assertSame(Role::Guest, $this->user->roleIn($this->organization));
    }

    private function assertTokenRejected(string $token): void
    {
        $this->actingAs($this->user)
            ->from('/dashboard')
            ->post('/invitation-acceptances', ['token' => $token])
            ->assertRedirect('/dashboard')
            ->assertSessionHasErrors('token');

        Event::assertNotDispatched(MemberJoined::class);
    }
}
