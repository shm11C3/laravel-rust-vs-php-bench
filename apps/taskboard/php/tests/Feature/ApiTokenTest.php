<?php

namespace Tests\Feature;

use App\Models\ApiToken;
use App\Models\User;
use Illuminate\Support\Carbon;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ApiTokenTest extends TestCase
{
    private User $user;

    protected function setUp(): void
    {
        parent::setUp();

        $this->user = User::factory()->create();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $token = ApiToken::factory()->for($this->user)->create();

        $this->get('/settings/tokens')->assertRedirect('/login');
        $this->post('/settings/tokens', ['name' => 'CI', 'abilities' => ['read']])->assertRedirect('/login');
        $this->delete("/settings/tokens/{$token->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_only_my_tokens_newest_first_without_hashes(): void
    {
        $older = ApiToken::factory()->for($this->user)->create(['name' => 'Laptop', 'last_used_at' => now()]);
        $newer = ApiToken::factory()->for($this->user)->abilities(['read'])->create(['name' => 'CI']);
        ApiToken::factory()->create();

        $this->actingAs($this->user)
            ->get('/settings/tokens')
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tokens/Index')
                ->has('tokens', 2)
                ->has('tokens.0', fn (Assert $token) => $token
                    ->where('id', $newer->id)
                    ->where('name', 'CI')
                    ->where('abilities', ['read'])
                    ->where('last_used_at', null)
                    ->where('expires_at', null)
                    ->has('created_at'))
                ->where('tokens.1.id', $older->id));
    }

    #[Test]
    public function creating_a_token_flashes_the_plain_text_once_and_stores_its_hash(): void
    {
        Carbon::setTestNow('2026-12-02 10:00:00');

        $response = $this->actingAs($this->user)
            ->post('/settings/tokens', ['name' => 'CI', 'abilities' => ['read', 'write'], 'expires_in_days' => 30])
            ->assertRedirect('/settings/tokens')
            ->assertSessionHas('success');

        $plainText = $response->getSession()->get('token');
        $this->assertMatchesRegularExpression('/^tb_[A-Za-z0-9]{40}$/', $plainText);

        $token = ApiToken::sole();
        $this->assertSame($this->user->id, $token->user_id);
        $this->assertSame(hash('sha256', $plainText), $token->token_hash);
        $this->assertSame(['read', 'write'], $token->abilities);
        $this->assertSame('2027-01-01 10:00:00', $token->expires_at->toDateTimeString());

        $this->get('/settings/tokens')->assertInertia(fn (Assert $page) => $page->where('flash.token', $plainText));
        $this->get('/settings/tokens')->assertInertia(fn (Assert $page) => $page->where('flash.token', null));
    }

    #[Test]
    public function the_flashed_token_reaches_the_page(): void
    {
        $this->actingAs($this->user)
            ->followingRedirects()
            ->post('/settings/tokens', ['name' => 'CI', 'abilities' => ['read'], 'expires_in_days' => null])
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tokens/Index')
                ->where('flash.token', fn (string $token) => str_starts_with($token, 'tb_')));

        $this->assertNull(ApiToken::sole()->expires_at);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $this->actingAs($this->user)
            ->from('/settings/tokens')
            ->post('/settings/tokens', ['name' => '', 'abilities' => [], 'expires_in_days' => 0])
            ->assertRedirect('/settings/tokens')
            ->assertSessionHasErrors(['name', 'abilities', 'expires_in_days']);

        $this->actingAs($this->user)
            ->post('/settings/tokens', ['name' => str_repeat('a', 51), 'abilities' => ['read', 'admin', 'read'], 'expires_in_days' => 366])
            ->assertSessionHasErrors(['name', 'abilities.1', 'abilities.2', 'expires_in_days']);

        $this->actingAs($this->user)
            ->post('/settings/tokens', ['name' => 'CI', 'abilities' => 'read'])
            ->assertSessionHasErrors(['abilities']);

        $this->assertSame(0, ApiToken::count());
    }

    #[Test]
    public function tokens_can_be_revoked_by_their_owner_only(): void
    {
        $mine = ApiToken::factory()->for($this->user)->create();
        $theirs = ApiToken::factory()->create();

        $this->actingAs($this->user)->delete("/settings/tokens/{$theirs->id}")->assertNotFound();

        $this->actingAs($this->user)
            ->delete("/settings/tokens/{$mine->id}")
            ->assertRedirect('/settings/tokens')
            ->assertSessionHas('success');

        $this->assertModelMissing($mine);
        $this->assertModelExists($theirs);
    }
}
