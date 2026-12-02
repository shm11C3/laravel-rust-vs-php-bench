<?php

namespace Tests\Feature;

use App\Mail\VerifyEmailMail;
use App\Models\User;
use App\Models\UserNotification;
use Illuminate\Support\Facades\Mail;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class AuthTest extends TestCase
{
    #[Test]
    public function root_redirects_to_the_dashboard(): void
    {
        $this->get('/')->assertRedirect('/dashboard');
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get('/dashboard')->assertRedirect('/login');
    }

    #[Test]
    public function login_page_renders(): void
    {
        $this->get('/login')->assertInertia(fn (Assert $page) => $page
            ->component('Auth/Login')
            ->where('auth.user', null)
            ->where('unread_notifications', 0));
    }

    #[Test]
    public function signed_in_users_are_sent_away_from_login(): void
    {
        $this->actingAs(User::factory()->create())->get('/login')->assertRedirect('/dashboard');
    }

    #[Test]
    public function users_can_log_in(): void
    {
        $user = User::factory()->create();

        $this->post('/login', ['email' => $user->email, 'password' => 'password'])
            ->assertRedirect('/dashboard');

        $this->assertAuthenticatedAs($user);
    }

    #[Test]
    public function login_rejects_wrong_credentials(): void
    {
        $user = User::factory()->create();

        $this->from('/login')
            ->post('/login', ['email' => $user->email, 'password' => 'wrong'])
            ->assertRedirect('/login')
            ->assertSessionHasErrors('email');

        $this->assertGuest();
    }

    #[Test]
    public function login_validates_input(): void
    {
        $this->from('/login')
            ->post('/login', ['email' => 'not-an-email'])
            ->assertRedirect('/login')
            ->assertSessionHasErrors(['email', 'password']);
    }

    #[Test]
    public function register_page_renders(): void
    {
        $this->get('/register')->assertInertia(fn (Assert $page) => $page->component('Auth/Register'));
    }

    #[Test]
    public function users_can_register(): void
    {
        Mail::fake();

        $this->post('/register', [
            'name' => 'Ada Lovelace',
            'email' => 'ada@example.com',
            'password' => 'secret-password',
            'password_confirmation' => 'secret-password',
            'timezone' => 'Asia/Tokyo',
        ])->assertRedirect('/dashboard');

        $user = User::firstWhere('email', 'ada@example.com');
        $this->assertSame('Asia/Tokyo', $user->timezone);
        $this->assertNull($user->email_verified_at);
        $this->assertAuthenticatedAs($user);
        Mail::assertSent(VerifyEmailMail::class, fn (VerifyEmailMail $mail) => $mail->hasTo('ada@example.com'));
    }

    #[Test]
    public function timezone_defaults_to_utc(): void
    {
        $this->post('/register', [
            'name' => 'Ada Lovelace',
            'email' => 'ada@example.com',
            'password' => 'secret-password',
            'password_confirmation' => 'secret-password',
            'timezone' => '',
        ])->assertRedirect('/dashboard');

        $this->assertSame('UTC', User::firstWhere('email', 'ada@example.com')->timezone);
    }

    #[Test]
    public function register_validates_input(): void
    {
        $taken = User::factory()->create();

        $this->from('/register')
            ->post('/register', [
                'name' => '',
                'email' => $taken->email,
                'password' => 'secret-password',
                'password_confirmation' => 'different',
                'timezone' => 'Mars/Olympus',
            ])
            ->assertRedirect('/register')
            ->assertSessionHasErrors(['name', 'email', 'password', 'timezone']);
    }

    #[Test]
    public function users_can_log_out(): void
    {
        $this->actingAs(User::factory()->create())
            ->post('/logout')
            ->assertRedirect('/login');

        $this->assertGuest();
    }

    #[Test]
    public function logout_requires_authentication(): void
    {
        $this->post('/logout')->assertRedirect('/login');
    }

    #[Test]
    public function shared_props_describe_the_signed_in_user(): void
    {
        $user = User::factory()->create(['timezone' => 'Europe/Paris']);
        UserNotification::factory()->for($user)->count(2)->create();
        UserNotification::factory()->for($user)->read()->create();
        UserNotification::factory()->create();

        $this->actingAs($user)->get('/dashboard')->assertInertia(fn (Assert $page) => $page
            ->where('auth.user', [
                'id' => $user->id,
                'name' => $user->name,
                'email' => $user->email,
                'timezone' => 'Europe/Paris',
                'email_verified_at' => $user->email_verified_at->toJSON(),
            ])
            ->where('flash.success', null)
            ->where('unread_notifications', 2));
    }
}
