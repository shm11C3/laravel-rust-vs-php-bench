<?php

namespace Tests\Feature;

use App\Mail\VerifyEmailMail;
use App\Models\User;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\URL;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class EmailVerificationTest extends TestCase
{
    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->user = User::factory()->unverified()->create(['email' => 'ada@example.com']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->post('/email/verification-notification')->assertRedirect('/login');
        $this->get($this->verificationUrl($this->user))->assertRedirect('/login');
    }

    #[Test]
    public function the_verification_mail_can_be_resent(): void
    {
        $this->actingAs($this->user)
            ->from('/dashboard')
            ->post('/email/verification-notification')
            ->assertRedirect('/dashboard')
            ->assertSessionHas('success');

        Mail::assertSent(VerifyEmailMail::class, fn (VerifyEmailMail $mail) => $mail->hasTo('ada@example.com'));
    }

    #[Test]
    public function verified_users_are_not_sent_another_mail(): void
    {
        $this->actingAs(User::factory()->create())
            ->from('/profile')
            ->post('/email/verification-notification')
            ->assertRedirect('/profile');

        Mail::assertNothingSent();
    }

    #[Test]
    public function the_mail_links_to_a_signed_verification_url(): void
    {
        $mail = new VerifyEmailMail($this->user);

        $mail->assertHasSubject('Verify your email address');
        $mail->assertSeeInHtml("/email/verify/{$this->user->id}/".sha1('ada@example.com'));
        $mail->assertSeeInHtml('signature=');
    }

    #[Test]
    public function the_signed_link_verifies_the_email(): void
    {
        $this->actingAs($this->user)
            ->get($this->verificationUrl($this->user))
            ->assertRedirect('/dashboard')
            ->assertSessionHas('success');

        $this->assertNotNull($this->user->fresh()->email_verified_at);
    }

    #[Test]
    public function an_invalid_link_is_forbidden(): void
    {
        $url = $this->verificationUrl($this->user);

        $this->actingAs($this->user)->get($url.'tampered')->assertForbidden();
        $this->actingAs($this->user)->get("/email/verify/{$this->user->id}/".sha1('ada@example.com'))->assertForbidden();
        $this->actingAs(User::factory()->unverified()->create())->get($url)->assertForbidden();
        $this->actingAs($this->user)
            ->get(URL::temporarySignedRoute('verification.verify', now()->addHour(), ['id' => $this->user->id, 'hash' => sha1('other@example.com')]))
            ->assertForbidden();

        $this->travel(61)->minutes();
        $this->actingAs($this->user)->get($url)->assertForbidden();

        $this->assertNull($this->user->fresh()->email_verified_at);
    }

    #[Test]
    public function unverified_users_see_it_in_the_shared_props(): void
    {
        $this->actingAs($this->user)->get('/dashboard')->assertInertia(fn ($page) => $page->where('auth.user.email_verified_at', null));
    }

    private function verificationUrl(User $user): string
    {
        return URL::temporarySignedRoute('verification.verify', now()->addMinutes(60), [
            'id' => $user->id,
            'hash' => sha1($user->email),
        ]);
    }
}
