<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Mail\VerifyEmailMail;
use App\Models\Organization;
use App\Models\User;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Mail;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ProfileTest extends TestCase
{
    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->user = User::factory()->create(['name' => 'Ada', 'email' => 'ada@example.com', 'timezone' => 'Europe/London']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get('/profile')->assertRedirect('/login');
        $this->put('/profile', ['name' => 'Ada'])->assertRedirect('/login');
        $this->put('/profile/password', [])->assertRedirect('/login');
        $this->delete('/profile', ['password' => 'password'])->assertRedirect('/login');
    }

    #[Test]
    public function edit_shows_the_profile_and_the_timezones(): void
    {
        $this->actingAs($this->user)->get('/profile')->assertInertia(fn (Assert $page) => $page
            ->component('Profile/Edit')
            ->where('user', [
                'id' => $this->user->id,
                'name' => 'Ada',
                'email' => 'ada@example.com',
                'timezone' => 'Europe/London',
                'email_verified_at' => $this->user->email_verified_at->toJSON(),
            ])
            ->where('timezones', fn ($timezones) => $timezones->contains('Asia/Tokyo') && $timezones->contains('UTC')));
    }

    #[Test]
    public function users_can_update_their_profile(): void
    {
        $this->actingAs($this->user)
            ->put('/profile', ['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'timezone' => 'Asia/Tokyo'])
            ->assertRedirect('/profile')
            ->assertSessionHas('success');

        $user = $this->user->fresh();
        $this->assertSame('Ada Lovelace', $user->name);
        $this->assertSame('Asia/Tokyo', $user->timezone);
        $this->assertNotNull($user->email_verified_at);
        Mail::assertNothingSent();
    }

    #[Test]
    public function changing_the_email_requires_verifying_it_again(): void
    {
        $this->actingAs($this->user)
            ->put('/profile', ['name' => 'Ada', 'email' => 'lovelace@example.com', 'timezone' => 'UTC'])
            ->assertRedirect('/profile');

        $user = $this->user->fresh();
        $this->assertSame('lovelace@example.com', $user->email);
        $this->assertNull($user->email_verified_at);
        Mail::assertSent(VerifyEmailMail::class, fn (VerifyEmailMail $mail) => $mail->hasTo('lovelace@example.com'));
    }

    #[Test]
    public function update_validates_input(): void
    {
        $taken = User::factory()->create();

        $this->actingAs($this->user)
            ->from('/profile')
            ->put('/profile', ['name' => str_repeat('a', 101), 'email' => $taken->email, 'timezone' => 'Mars/Olympus'])
            ->assertRedirect('/profile')
            ->assertSessionHasErrors(['name', 'email', 'timezone']);

        $this->actingAs($this->user)
            ->put('/profile', ['name' => '', 'email' => 'not-an-email', 'timezone' => ''])
            ->assertSessionHasErrors(['name', 'email', 'timezone']);

        $this->assertSame('Ada', $this->user->fresh()->name);
    }

    #[Test]
    public function users_can_change_their_password(): void
    {
        $this->actingAs($this->user)
            ->put('/profile/password', [
                'current_password' => 'password',
                'password' => 'new-password',
                'password_confirmation' => 'new-password',
            ])
            ->assertRedirect('/profile')
            ->assertSessionHas('success');

        $this->assertTrue(Hash::check('new-password', $this->user->fresh()->password));
    }

    #[Test]
    public function changing_the_password_needs_the_current_one(): void
    {
        $this->actingAs($this->user)
            ->from('/profile')
            ->put('/profile/password', [
                'current_password' => 'wrong',
                'password' => 'short',
                'password_confirmation' => 'different',
            ])
            ->assertRedirect('/profile')
            ->assertSessionHasErrors(['current_password', 'password']);

        $this->actingAs($this->user)
            ->put('/profile/password', [])
            ->assertSessionHasErrors(['current_password', 'password']);

        $this->assertTrue(Hash::check('password', $this->user->fresh()->password));
    }

    #[Test]
    public function users_can_delete_their_account(): void
    {
        $organization = Organization::factory()->create();
        $this->memberOf($organization, Role::Owner);
        $this->user->memberships()->create(['organization_id' => $organization->id, 'role' => Role::Owner]);
        $project = $this->projectIn($organization, ['visibility' => 'private']);
        $project->members()->attach($this->user);
        $assigned = $this->taskIn($project, ['assignee_id' => $this->user->id, 'reporter_id' => $this->user->id]);

        $this->actingAs($this->user)
            ->delete('/profile', ['password' => 'password'])
            ->assertRedirect('/login')
            ->assertSessionHas('success');

        $this->assertGuest();
        $this->assertModelMissing($this->user);
        $this->assertDatabaseMissing('memberships', ['user_id' => $this->user->id]);
        $this->assertDatabaseMissing('project_members', ['user_id' => $this->user->id]);
        $assigned->refresh();
        $this->assertNull($assigned->assignee_id);
        $this->assertNull($assigned->reporter_id);
    }

    #[Test]
    public function deleting_the_account_needs_the_password(): void
    {
        $this->actingAs($this->user)
            ->from('/profile')
            ->delete('/profile', ['password' => 'wrong'])
            ->assertRedirect('/profile')
            ->assertSessionHasErrors('password');

        $this->actingAs($this->user)->delete('/profile', [])->assertSessionHasErrors('password');

        $this->assertModelExists($this->user);
    }

    #[Test]
    public function the_last_owner_of_an_organization_cannot_delete_their_account(): void
    {
        $organization = Organization::factory()->create();
        $this->user->memberships()->create(['organization_id' => $organization->id, 'role' => Role::Owner]);
        $this->memberOf($organization, Role::Admin);

        $this->actingAs($this->user)
            ->from('/profile')
            ->delete('/profile', ['password' => 'password'])
            ->assertRedirect('/profile')
            ->assertSessionHasErrors('account')
            ->assertSessionDoesntHaveErrors('password');

        $this->assertModelExists($this->user);
        $this->assertAuthenticatedAs($this->user);
    }
}
