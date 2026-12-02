<?php

namespace Tests\Feature;

use App\Mail\PasswordResetMail;
use App\Models\User;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Password;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class PasswordResetTest extends TestCase
{
    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->user = User::factory()->create(['email' => 'ada@example.com']);
    }

    #[Test]
    public function the_pages_render_for_guests(): void
    {
        $this->get('/forgot-password')->assertInertia(fn (Assert $page) => $page->component('Auth/ForgotPassword'));

        $this->get('/reset-password/some-token?email=ada%40example.com')->assertInertia(fn (Assert $page) => $page
            ->component('Auth/ResetPassword')
            ->where('token', 'some-token')
            ->where('email', 'ada@example.com'));
    }

    #[Test]
    public function signed_in_users_are_sent_away(): void
    {
        $this->actingAs($this->user)->get('/forgot-password')->assertRedirect('/dashboard');
        $this->actingAs($this->user)->post('/forgot-password', ['email' => 'ada@example.com'])->assertRedirect('/dashboard');
        $this->actingAs($this->user)->get('/reset-password/token')->assertRedirect('/dashboard');
        $this->actingAs($this->user)->post('/reset-password', [])->assertRedirect('/dashboard');

        Mail::assertNothingSent();
    }

    #[Test]
    public function a_reset_link_is_mailed_and_only_its_hash_is_stored(): void
    {
        $this->post('/forgot-password', ['email' => 'ada@example.com'])
            ->assertRedirect('/forgot-password')
            ->assertSessionHas('success');

        $token = null;
        Mail::assertSent(PasswordResetMail::class, function (PasswordResetMail $mail) use (&$token) {
            $token = $mail->token;

            return $mail->hasTo('ada@example.com');
        });

        $mail = new PasswordResetMail($this->user, $token);
        $mail->assertSeeInHtml("/reset-password/{$token}?email=ada%40example.com", escape: false);

        $stored = $this->app['db']->table('password_reset_tokens')->where('email', 'ada@example.com')->value('token');
        $this->assertNotSame($token, $stored);
        $this->assertTrue(Hash::check($token, $stored));
    }

    #[Test]
    public function unknown_addresses_get_the_same_answer(): void
    {
        $this->post('/forgot-password', ['email' => 'nobody@example.com'])
            ->assertRedirect('/forgot-password')
            ->assertSessionHas('success')
            ->assertSessionHasNoErrors();

        Mail::assertNothingSent();
    }

    #[Test]
    public function the_reset_link_request_validates_the_email(): void
    {
        $this->from('/forgot-password')
            ->post('/forgot-password', ['email' => 'not-an-email'])
            ->assertRedirect('/forgot-password')
            ->assertSessionHasErrors('email');

        $this->post('/forgot-password', [])->assertSessionHasErrors('email');
    }

    #[Test]
    public function the_password_can_be_reset_with_the_token(): void
    {
        $token = Password::createToken($this->user);

        $this->post('/reset-password', [
            'token' => $token,
            'email' => 'ada@example.com',
            'password' => 'brand-new-password',
            'password_confirmation' => 'brand-new-password',
        ])->assertRedirect('/login')->assertSessionHas('success');

        $this->assertTrue(Hash::check('brand-new-password', $this->user->fresh()->password));
        $this->assertDatabaseMissing('password_reset_tokens', ['email' => 'ada@example.com']);
    }

    #[Test]
    public function an_invalid_or_expired_token_is_an_email_error(): void
    {
        $payload = ['email' => 'ada@example.com', 'password' => 'brand-new-password', 'password_confirmation' => 'brand-new-password'];

        $this->from('/reset-password/wrong')
            ->post('/reset-password', [...$payload, 'token' => 'wrong'])
            ->assertRedirect('/reset-password/wrong')
            ->assertSessionHasErrors('email');

        $token = Password::createToken($this->user);
        $this->travel(61)->minutes();

        $this->post('/reset-password', [...$payload, 'token' => $token])->assertSessionHasErrors('email');

        $this->assertTrue(Hash::check('password', $this->user->fresh()->password));
    }

    #[Test]
    public function the_reset_validates_input(): void
    {
        $this->from('/reset-password/token')
            ->post('/reset-password', ['token' => '', 'email' => 'nope', 'password' => 'short', 'password_confirmation' => 'other'])
            ->assertRedirect('/reset-password/token')
            ->assertSessionHasErrors(['token', 'email', 'password']);
    }
}
