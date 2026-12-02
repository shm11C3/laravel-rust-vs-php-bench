<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\User;
use App\Models\Webhook;
use App\Models\WebhookDelivery;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class WebhookTest extends TestCase
{
    private Organization $organization;

    private User $admin;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->admin = $this->memberOf($this->organization, Role::Admin);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $webhook = Webhook::factory()->for($this->organization)->create();

        $this->get("/organizations/{$this->organization->id}/webhooks")->assertRedirect('/login');
        $this->post("/organizations/{$this->organization->id}/webhooks", $this->payload())->assertRedirect('/login');
        $this->put("/webhooks/{$webhook->id}", $this->payload())->assertRedirect('/login');
        $this->delete("/webhooks/{$webhook->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_webhooks_with_their_latest_deliveries_but_no_secret(): void
    {
        $webhook = Webhook::factory()->for($this->organization)->create(['url' => 'https://example.com/hook']);
        $quiet = Webhook::factory()->for($this->organization)->create();
        Webhook::factory()->create();
        foreach (range(1, 6) as $hoursAgo) {
            WebhookDelivery::factory()->for($webhook)->create(['attempted_at' => now()->subHours($hoursAgo), 'status_code' => 200 + $hoursAgo]);
        }

        $this->actingAs($this->admin)
            ->get("/organizations/{$this->organization->id}/webhooks")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Webhooks/Index')
                ->where('organization.id', $this->organization->id)
                ->has('webhooks', 2)
                ->where('webhooks.0.id', $webhook->id)
                ->where('webhooks.0.url', 'https://example.com/hook')
                ->where('webhooks.0.events', ['task.created'])
                ->missing('webhooks.0.secret')
                ->has('webhooks.0.recent_deliveries', 5)
                ->where('webhooks.0.recent_deliveries.0.status_code', 201)
                ->where('webhooks.0.recent_deliveries.4.status_code', 205)
                ->where('webhooks.1.id', $quiet->id)
                ->where('webhooks.1.recent_deliveries', []));
    }

    #[Test]
    public function only_admins_manage_webhooks(): void
    {
        $webhook = Webhook::factory()->for($this->organization)->create();
        $member = $this->memberOf($this->organization);
        $outsider = User::factory()->create();

        $this->actingAs($member)->get("/organizations/{$this->organization->id}/webhooks")->assertForbidden();
        $this->actingAs($member)->post("/organizations/{$this->organization->id}/webhooks", $this->payload())->assertForbidden();
        $this->actingAs($member)->put("/webhooks/{$webhook->id}", $this->payload())->assertForbidden();
        $this->actingAs($member)->delete("/webhooks/{$webhook->id}")->assertForbidden();
        $this->actingAs($outsider)->get("/organizations/{$this->organization->id}/webhooks")->assertNotFound();
        $this->actingAs($outsider)->post("/organizations/{$this->organization->id}/webhooks", $this->payload())->assertNotFound();
        $this->actingAs($outsider)->put("/webhooks/{$webhook->id}", $this->payload())->assertNotFound();
        $this->actingAs($outsider)->delete("/webhooks/{$webhook->id}")->assertNotFound();

        $this->assertDatabaseCount('webhooks', 1);
    }

    #[Test]
    public function admins_can_create_webhooks_with_a_random_secret(): void
    {
        $this->actingAs($this->admin)
            ->post("/organizations/{$this->organization->id}/webhooks", $this->payload(['enabled' => false]))
            ->assertRedirect("/organizations/{$this->organization->id}/webhooks")
            ->assertSessionHas('success');

        $webhook = Webhook::sole();
        $this->assertSame($this->organization->id, $webhook->organization_id);
        $this->assertSame('https://example.com/hooks', $webhook->url);
        $this->assertSame(['task.created', 'comment.posted'], $webhook->events);
        $this->assertFalse($webhook->enabled);
        $this->assertMatchesRegularExpression('/^[0-9a-f]{64}$/', $webhook->secret);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $url = "/organizations/{$this->organization->id}/webhooks";

        $this->actingAs($this->admin)
            ->from($url)
            ->post($url, ['url' => 'ftp://example.com', 'events' => [], 'enabled' => 'yes please'])
            ->assertRedirect($url)
            ->assertSessionHasErrors(['url', 'events', 'enabled']);

        $this->actingAs($this->admin)
            ->post($url, ['url' => 'https://example.com/'.str_repeat('a', 2000), 'events' => ['task.created', 'task.created', 'task.deleted']])
            ->assertSessionHasErrors(['url', 'events.0', 'events.1', 'events.2']);

        $this->actingAs($this->admin)->post($url, ['events' => ['member.joined']])->assertSessionHasErrors('url');

        $this->assertDatabaseCount('webhooks', 0);
    }

    #[Test]
    public function admins_can_update_webhooks_and_rotate_the_secret(): void
    {
        $webhook = Webhook::factory()->for($this->organization)->create();
        $secret = $webhook->secret;

        $this->actingAs($this->admin)
            ->put("/webhooks/{$webhook->id}", $this->payload(['url' => 'http://example.org/new', 'events' => ['member.joined'], 'enabled' => false, 'rotate_secret' => false]))
            ->assertRedirect("/organizations/{$this->organization->id}/webhooks")
            ->assertSessionHas('success');

        $webhook->refresh();
        $this->assertSame('http://example.org/new', $webhook->url);
        $this->assertSame(['member.joined'], $webhook->events);
        $this->assertFalse($webhook->enabled);
        $this->assertSame($secret, $webhook->secret);

        $this->actingAs($this->admin)->put("/webhooks/{$webhook->id}", $this->payload(['rotate_secret' => true]));

        $this->assertNotSame($secret, $webhook->fresh()->secret);
        $this->assertMatchesRegularExpression('/^[0-9a-f]{64}$/', $webhook->fresh()->secret);
    }

    #[Test]
    public function update_validates_input(): void
    {
        $webhook = Webhook::factory()->for($this->organization)->create();

        $this->actingAs($this->admin)
            ->put("/webhooks/{$webhook->id}", ['url' => 'not a url', 'events' => ['nope'], 'rotate_secret' => 'sure'])
            ->assertSessionHasErrors(['url', 'events.0', 'rotate_secret']);
    }

    #[Test]
    public function admins_can_delete_webhooks(): void
    {
        $webhook = Webhook::factory()->for($this->organization)->create();
        WebhookDelivery::factory()->for($webhook)->create();

        $this->actingAs($this->admin)
            ->delete("/webhooks/{$webhook->id}")
            ->assertRedirect("/organizations/{$this->organization->id}/webhooks")
            ->assertSessionHas('success');

        $this->assertModelMissing($webhook);
        $this->assertDatabaseCount('webhook_deliveries', 0);
    }

    /**
     * @param  array<string, mixed>  $overrides
     * @return array<string, mixed>
     */
    private function payload(array $overrides = []): array
    {
        return [
            'url' => 'https://example.com/hooks',
            'events' => ['task.created', 'comment.posted'],
            'enabled' => true,
            ...$overrides,
        ];
    }
}
