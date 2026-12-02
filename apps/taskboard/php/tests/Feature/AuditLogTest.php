<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\AuditLog;
use App\Models\AutomationRule;
use App\Models\Invitation;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\User;
use App\Models\Webhook;
use Illuminate\Support\Facades\Mail;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class AuditLogTest extends TestCase
{
    private Organization $organization;

    private User $owner;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->organization = Organization::factory()->create(['name' => 'Acme', 'plan' => 'team']);
        $this->owner = $this->memberOf($this->organization, Role::Owner);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->get("/organizations/{$this->organization->id}/audit-logs")->assertRedirect('/login');
    }

    #[Test]
    public function only_admins_can_read_the_audit_log(): void
    {
        $this->actingAs($this->memberOf($this->organization))->get("/organizations/{$this->organization->id}/audit-logs")->assertForbidden();
        $this->actingAs(User::factory()->create())->get("/organizations/{$this->organization->id}/audit-logs")->assertNotFound();
        $this->actingAs($this->memberOf($this->organization, Role::Admin))->get("/organizations/{$this->organization->id}/audit-logs")->assertOk();
    }

    #[Test]
    public function index_lists_the_newest_entries_first_thirty_per_page(): void
    {
        $old = AuditLog::factory()->for($this->organization)->for($this->owner)->create(['created_at' => now()->subDay()]);
        AuditLog::factory()->for($this->organization)->count(30)->create();
        AuditLog::factory()->create();
        $anonymous = AuditLog::factory()->for($this->organization)->create(['user_id' => null, 'created_at' => now()->addMinute()]);

        $this->actingAs($this->owner)
            ->get("/organizations/{$this->organization->id}/audit-logs")
            ->assertInertia(fn (Assert $page) => $page
                ->component('AuditLogs/Index')
                ->where('organization.id', $this->organization->id)
                ->where('logs.total', 32)
                ->where('logs.per_page', 30)
                ->has('logs.data', 30)
                ->where('logs.data.0.id', $anonymous->id)
                ->where('logs.data.0.user', null)
                ->where('filters', ['action' => null, 'user' => null])
                ->where('actions', AuditLog::ACTIONS));

        $this->actingAs($this->owner)
            ->get("/organizations/{$this->organization->id}/audit-logs?page=2")
            ->assertInertia(fn (Assert $page) => $page
                ->has('logs.data', 2)
                ->where('logs.data.1', [
                    'id' => $old->id,
                    'action' => 'organization.updated',
                    'subject_type' => 'organization',
                    'subject_id' => $this->organization->id,
                    'changes' => ['name' => ['Before', 'After']],
                    'ip_address' => '127.0.0.1',
                    'created_at' => $old->created_at->toJSON(),
                    'user' => ['id' => $this->owner->id, 'name' => $this->owner->name],
                ]));
    }

    #[Test]
    public function index_filters_by_action_and_user(): void
    {
        $match = AuditLog::factory()->for($this->organization)->for($this->owner)->create(['action' => 'project.created']);
        AuditLog::factory()->for($this->organization)->for($this->owner)->create(['action' => 'project.deleted']);
        AuditLog::factory()->for($this->organization)->create(['action' => 'project.created']);

        $this->actingAs($this->owner)
            ->get("/organizations/{$this->organization->id}/audit-logs?action=project.created&user={$this->owner->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->has('logs.data', 1)
                ->where('logs.data.0.id', $match->id)
                ->where('filters', ['action' => 'project.created', 'user' => $this->owner->id]));

        $this->actingAs($this->owner)
            ->get("/organizations/{$this->organization->id}/audit-logs?action=task.created&user=me")
            ->assertInertia(fn (Assert $page) => $page
                ->has('logs.data', 3)
                ->where('filters', ['action' => null, 'user' => null]));
    }

    #[Test]
    public function organization_updates_record_the_changed_fields(): void
    {
        $this->actingAs($this->owner)->put("/organizations/{$this->organization->id}", ['name' => 'Acme Inc', 'plan' => 'team']);
        $this->actingAs($this->owner)->put("/organizations/{$this->organization->id}", ['name' => 'Acme Inc', 'plan' => 'team']);

        $log = AuditLog::sole();
        $this->assertSame('organization.updated', $log->action);
        $this->assertSame('organization', $log->subject_type);
        $this->assertSame($this->organization->id, $log->subject_id);
        $this->assertSame($this->organization->id, $log->organization_id);
        $this->assertSame($this->owner->id, $log->user_id);
        $this->assertSame('127.0.0.1', $log->ip_address);
        $this->assertSame(['name' => ['Acme', 'Acme Inc']], $log->changes);
    }

    #[Test]
    public function membership_changes_are_recorded(): void
    {
        $user = $this->memberOf($this->organization);
        $membership = Membership::query()->whereBelongsTo($user)->sole();

        $this->actingAs($this->owner)->put("/memberships/{$membership->id}", ['role' => 'admin']);
        $this->actingAs($this->owner)->put("/memberships/{$membership->id}", ['role' => 'admin']);
        $this->actingAs($this->owner)->delete("/memberships/{$membership->id}");

        $this->assertLogs([
            ['membership.role_changed', 'membership', $membership->id, ['role' => ['member', 'admin'], 'user_id' => $user->id]],
            ['membership.removed', 'membership', $membership->id, ['user_id' => $user->id, 'role' => 'admin']],
        ]);
    }

    #[Test]
    public function invitations_are_recorded(): void
    {
        $this->actingAs($this->owner)->post("/organizations/{$this->organization->id}/invitations", ['email' => 'new@example.com', 'role' => 'guest']);
        $invitation = Invitation::sole();
        $this->actingAs($this->owner)->delete("/invitations/{$invitation->id}");

        $this->assertLogs([
            ['invitation.created', 'invitation', $invitation->id, ['email' => 'new@example.com', 'role' => 'guest']],
            ['invitation.revoked', 'invitation', $invitation->id, ['email' => 'new@example.com', 'role' => 'guest']],
        ]);
    }

    #[Test]
    public function project_lifecycle_is_recorded(): void
    {
        $this->actingAs($this->owner)->post("/organizations/{$this->organization->id}/projects", [
            'key' => 'web', 'name' => 'Website', 'visibility' => 'organization',
        ]);
        $project = $this->organization->projects()->sole();

        $this->actingAs($this->owner)->post("/projects/{$project->id}/archive");
        $this->actingAs($this->owner)->post("/projects/{$project->id}/archive");
        $this->actingAs($this->owner)->delete("/projects/{$project->id}/archive");
        $this->actingAs($this->owner)->delete("/projects/{$project->id}/archive");
        $this->actingAs($this->owner)->delete("/projects/{$project->id}");

        $subject = ['key' => 'WEB', 'name' => 'Website'];
        $this->assertLogs([
            ['project.created', 'project', $project->id, $subject],
            ['project.archived', 'project', $project->id, $subject],
            ['project.unarchived', 'project', $project->id, $subject],
            ['project.deleted', 'project', $project->id, $subject],
        ]);
    }

    #[Test]
    public function webhook_changes_are_recorded_without_the_secret(): void
    {
        $this->actingAs($this->owner)->post("/organizations/{$this->organization->id}/webhooks", [
            'url' => 'https://example.com/a', 'events' => ['task.created'],
        ]);
        $webhook = Webhook::sole();

        $this->actingAs($this->owner)->put("/webhooks/{$webhook->id}", ['url' => 'https://example.com/a', 'events' => ['task.created'], 'enabled' => false]);
        $this->actingAs($this->owner)->put("/webhooks/{$webhook->id}", ['url' => 'https://example.com/b', 'events' => ['task.created'], 'enabled' => false, 'rotate_secret' => true]);
        $this->actingAs($this->owner)->put("/webhooks/{$webhook->id}", ['url' => 'https://example.com/b', 'events' => ['task.created'], 'enabled' => false]);
        $this->actingAs($this->owner)->delete("/webhooks/{$webhook->id}");

        $this->assertLogs([
            ['webhook.created', 'webhook', $webhook->id, ['url' => 'https://example.com/a']],
            ['webhook.updated', 'webhook', $webhook->id, ['url' => 'https://example.com/a', 'enabled' => [true, false]]],
            ['webhook.updated', 'webhook', $webhook->id, ['url' => ['https://example.com/a', 'https://example.com/b']]],
            ['webhook.secret_rotated', 'webhook', $webhook->id, ['url' => 'https://example.com/b']],
            ['webhook.deleted', 'webhook', $webhook->id, ['url' => 'https://example.com/b']],
        ]);
    }

    #[Test]
    public function automation_rule_changes_are_recorded(): void
    {
        $project = $this->projectIn($this->organization);
        $payload = [
            'project_id' => $project->id,
            'name' => 'Escalate',
            'trigger' => 'task_created',
            'conditions' => [],
            'actions' => [['type' => 'set_priority', 'value' => 'high']],
        ];

        $this->actingAs($this->owner)->post("/organizations/{$this->organization->id}/automation-rules", $payload);
        $rule = AutomationRule::sole();
        $this->actingAs($this->owner)->put("/automation-rules/{$rule->id}", [...$payload, 'name' => 'Escalate faster', 'trigger' => 'task_moved']);
        $this->actingAs($this->owner)->delete("/automation-rules/{$rule->id}");

        $this->assertLogs([
            ['automation_rule.created', 'automation_rule', $rule->id, ['name' => 'Escalate']],
            ['automation_rule.updated', 'automation_rule', $rule->id, ['name' => ['Escalate', 'Escalate faster'], 'trigger' => ['task_created', 'task_moved']]],
            ['automation_rule.deleted', 'automation_rule', $rule->id, ['name' => 'Escalate faster']],
        ]);
    }

    #[Test]
    public function refused_actions_record_nothing(): void
    {
        $member = $this->memberOf($this->organization);

        $this->actingAs($member)->put("/organizations/{$this->organization->id}", ['name' => 'Hacked', 'plan' => 'free'])->assertForbidden();
        $this->actingAs($this->owner)->put("/organizations/{$this->organization->id}", ['name' => '', 'plan' => 'free'])->assertSessionHasErrors('name');

        $this->assertDatabaseCount('audit_logs', 0);
    }

    /**
     * jsonb reorders object keys, so changes are compared regardless of key order.
     *
     * @param  list<array{string, string, int, array<string, mixed>}>  $expected  action, subject type, subject id, changes
     */
    private function assertLogs(array $expected): void
    {
        $logs = AuditLog::query()->orderBy('id')->get();

        $this->assertEquals($expected, $logs->map(fn (AuditLog $log) => [$log->action, $log->subject_type, $log->subject_id, $log->changes])->all());
        $this->assertTrue($logs->every(fn (AuditLog $log) => $log->organization_id === $this->organization->id
            && $log->user_id === $this->owner->id
            && $log->ip_address === '127.0.0.1'));
    }
}
