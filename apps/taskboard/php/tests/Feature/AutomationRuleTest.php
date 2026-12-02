<?php

namespace Tests\Feature;

use App\Enums\AutomationTrigger;
use App\Enums\Role;
use App\Models\AutomationRule;
use App\Models\Column;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class AutomationRuleTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $admin;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['name' => 'Website']);
        $this->admin = $this->memberOf($this->organization, Role::Admin, ['name' => 'Ada']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $rule = AutomationRule::factory()->for($this->project)->create();

        $this->get("/organizations/{$this->organization->id}/automation-rules")->assertRedirect('/login');
        $this->post("/organizations/{$this->organization->id}/automation-rules", $this->payload())->assertRedirect('/login');
        $this->put("/automation-rules/{$rule->id}", $this->payload())->assertRedirect('/login');
        $this->delete("/automation-rules/{$rule->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_rules_projects_and_members(): void
    {
        $rule = AutomationRule::factory()->for($this->project)->create(['name' => 'Escalate']);
        AutomationRule::factory()->create();
        $label = Label::factory()->for($this->project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $private = $this->projectIn($this->organization, ['name' => 'Accounting', 'visibility' => 'private']);
        $guest = $this->memberOf($this->organization, Role::Guest, ['name' => 'Gus']);
        $todo = $this->project->columns()->first();

        $this->actingAs($this->admin)
            ->get("/organizations/{$this->organization->id}/automation-rules")
            ->assertInertia(fn (Assert $page) => $page
                ->component('AutomationRules/Index')
                ->where('organization.id', $this->organization->id)
                ->has('rules', 1)
                ->where('rules.0.id', $rule->id)
                ->where('rules.0.name', 'Escalate')
                ->where('rules.0.trigger', 'task_created')
                ->where('rules.0.actions', [['type' => 'set_priority', 'value' => 'high']])
                ->where('rules.0.project', ['id' => $this->project->id, 'name' => 'Website'])
                ->has('projects', 2)
                ->where('projects.0.id', $private->id)
                ->where('projects.1.id', $this->project->id)
                ->has('projects.1.columns', 3)
                ->where('projects.1.columns.0', ['id' => $todo->id, 'name' => 'To Do'])
                ->where('projects.1.labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']])
                ->where('members', [
                    ['id' => $this->admin->id, 'name' => 'Ada'],
                    ['id' => $guest->id, 'name' => 'Gus'],
                ]));
    }

    #[Test]
    public function only_admins_manage_rules(): void
    {
        $rule = AutomationRule::factory()->for($this->project)->create();
        $member = $this->memberOf($this->organization);
        $outsider = User::factory()->create();

        $this->actingAs($member)->get("/organizations/{$this->organization->id}/automation-rules")->assertForbidden();
        $this->actingAs($member)->post("/organizations/{$this->organization->id}/automation-rules", $this->payload())->assertForbidden();
        $this->actingAs($member)->put("/automation-rules/{$rule->id}", $this->payload())->assertForbidden();
        $this->actingAs($member)->delete("/automation-rules/{$rule->id}")->assertForbidden();
        $this->actingAs($outsider)->get("/organizations/{$this->organization->id}/automation-rules")->assertNotFound();
        $this->actingAs($outsider)->post("/organizations/{$this->organization->id}/automation-rules", $this->payload())->assertNotFound();
        $this->actingAs($outsider)->put("/automation-rules/{$rule->id}", $this->payload())->assertNotFound();
        $this->actingAs($outsider)->delete("/automation-rules/{$rule->id}")->assertNotFound();

        $this->assertDatabaseCount('automation_rules', 1);
    }

    #[Test]
    public function admins_can_create_rules(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $done = $this->project->columns()->where('is_done', true)->first();

        $this->actingAs($this->admin)
            ->post("/organizations/{$this->organization->id}/automation-rules", $this->payload([
                'trigger' => 'task_moved',
                'enabled' => false,
                'conditions' => [
                    ['field' => 'label', 'operator' => 'is', 'value' => (string) $label->id],
                    ['field' => 'assignee', 'operator' => 'is_not_set', 'value' => 42],
                    ['field' => 'priority', 'operator' => 'is_not', 'value' => 'low'],
                ],
                'actions' => [
                    ['type' => 'set_assignee', 'value' => $this->admin->id],
                    ['type' => 'move_to_column', 'value' => $done->id],
                    ['type' => 'post_comment', 'value' => 'Moved automatically'],
                ],
            ]))
            ->assertRedirect("/organizations/{$this->organization->id}/automation-rules")
            ->assertSessionHas('success');

        $rule = AutomationRule::sole();
        $this->assertSame($this->organization->id, $rule->organization_id);
        $this->assertSame($this->project->id, $rule->project_id);
        $this->assertSame(AutomationTrigger::TaskMoved, $rule->trigger);
        $this->assertFalse($rule->enabled);
        $this->assertEquals([
            ['field' => 'label', 'operator' => 'is', 'value' => $label->id],
            ['field' => 'assignee', 'operator' => 'is_not_set', 'value' => null],
            ['field' => 'priority', 'operator' => 'is_not', 'value' => 'low'],
        ], $rule->conditions);
        $this->assertSame($label->id, $rule->conditions[0]['value']);
        $this->assertEquals([
            ['type' => 'set_assignee', 'value' => $this->admin->id],
            ['type' => 'move_to_column', 'value' => $done->id],
            ['type' => 'post_comment', 'value' => 'Moved automatically'],
        ], $rule->actions);
    }

    #[Test]
    public function rules_are_enabled_unless_said_otherwise(): void
    {
        $payload = $this->payload();
        unset($payload['enabled']);

        $this->actingAs($this->admin)->post("/organizations/{$this->organization->id}/automation-rules", $payload);

        $this->assertTrue(AutomationRule::sole()->enabled);
    }

    #[Test]
    public function store_validates_the_rule(): void
    {
        $url = "/organizations/{$this->organization->id}/automation-rules";

        $this->actingAs($this->admin)
            ->from($url)
            ->post($url, [
                'project_id' => $this->projectIn(Organization::factory()->create())->id,
                'name' => str_repeat('a', 101),
                'trigger' => 'task_deleted',
                'enabled' => 'maybe',
                'actions' => [],
            ])
            ->assertRedirect($url)
            ->assertSessionHasErrors(['project_id', 'name', 'trigger', 'enabled', 'conditions', 'actions']);

        $this->actingAs($this->admin)
            ->post($url, $this->payload([
                'conditions' => [['field' => 'due_on', 'operator' => 'before', 'value' => null]],
                'actions' => [['type' => 'delete_task', 'value' => null]],
            ]))
            ->assertSessionHasErrors(['conditions.0.field', 'conditions.0.operator', 'actions.0.type']);

        $this->assertDatabaseCount('automation_rules', 0);
    }

    #[Test]
    public function values_must_fit_the_field_or_action(): void
    {
        $otherProject = $this->projectIn($this->organization);
        $foreignLabel = Label::factory()->for($otherProject)->create();
        $foreignColumn = $otherProject->columns()->first();
        $outsider = User::factory()->create();

        $this->actingAs($this->admin)
            ->post("/organizations/{$this->organization->id}/automation-rules", $this->payload([
                'conditions' => [
                    ['field' => 'priority', 'operator' => 'is', 'value' => 'critical'],
                    ['field' => 'label', 'operator' => 'is', 'value' => $foreignLabel->id],
                    ['field' => 'column', 'operator' => 'is_not', 'value' => null],
                    ['field' => 'assignee', 'operator' => 'is', 'value' => $outsider->id],
                    ['field' => 'assignee', 'operator' => 'is', 'value' => null],
                    ['field' => 'label', 'operator' => 'is_set', 'value' => 'anything'],
                ],
                'actions' => [
                    ['type' => 'set_assignee', 'value' => $outsider->id],
                    ['type' => 'add_label', 'value' => null],
                    ['type' => 'set_priority', 'value' => 'whenever'],
                    ['type' => 'move_to_column', 'value' => $foreignColumn->id],
                    ['type' => 'post_comment', 'value' => str_repeat('a', 1001)],
                    ['type' => 'post_comment', 'value' => ''],
                    ['type' => 'set_assignee', 'value' => null],
                ],
            ]))
            ->assertSessionHasErrors([
                'conditions.0.value', 'conditions.1.value', 'conditions.2.value', 'conditions.3.value',
                'actions.0.value', 'actions.1.value', 'actions.2.value', 'actions.3.value', 'actions.4.value', 'actions.5.value',
            ])
            ->assertSessionDoesntHaveErrors(['conditions.4.value', 'conditions.5.value', 'actions.6.value']);
    }

    #[Test]
    public function a_bad_project_does_not_flag_every_label_and_column(): void
    {
        $label = Label::factory()->for($this->project)->create();

        $this->actingAs($this->admin)
            ->post("/organizations/{$this->organization->id}/automation-rules", $this->payload([
                'project_id' => 999999,
                'actions' => [['type' => 'add_label', 'value' => $label->id]],
            ]))
            ->assertSessionHasErrors('project_id')
            ->assertSessionDoesntHaveErrors('actions.0.value');
    }

    #[Test]
    public function admins_can_update_rules(): void
    {
        $rule = AutomationRule::factory()->for($this->project)->create(['name' => 'Old']);
        $column = Column::query()->where('project_id', $this->project->id)->orderBy('position')->skip(1)->first();

        $this->actingAs($this->admin)
            ->put("/automation-rules/{$rule->id}", $this->payload([
                'name' => 'New',
                'trigger' => 'task_completed',
                'conditions' => [['field' => 'column', 'operator' => 'is', 'value' => $column->id]],
                'actions' => [['type' => 'set_priority', 'value' => 'low']],
            ]))
            ->assertRedirect("/organizations/{$this->organization->id}/automation-rules")
            ->assertSessionHas('success');

        $rule->refresh();
        $this->assertSame('New', $rule->name);
        $this->assertSame(AutomationTrigger::TaskCompleted, $rule->trigger);
        $this->assertEquals([['field' => 'column', 'operator' => 'is', 'value' => $column->id]], $rule->conditions);
        $this->assertEquals([['type' => 'set_priority', 'value' => 'low']], $rule->actions);
    }

    #[Test]
    public function update_validates_against_the_rules_organization(): void
    {
        $rule = AutomationRule::factory()->for($this->project)->create();
        $foreignProject = $this->projectIn(Organization::factory()->create());

        $this->actingAs($this->admin)
            ->put("/automation-rules/{$rule->id}", $this->payload(['project_id' => $foreignProject->id, 'actions' => []]))
            ->assertSessionHasErrors(['project_id', 'actions']);
    }

    #[Test]
    public function admins_can_delete_rules(): void
    {
        $rule = AutomationRule::factory()->for($this->project)->create();

        $this->actingAs($this->admin)
            ->delete("/automation-rules/{$rule->id}")
            ->assertRedirect("/organizations/{$this->organization->id}/automation-rules")
            ->assertSessionHas('success');

        $this->assertModelMissing($rule);
    }

    /**
     * @param  array<string, mixed>  $overrides
     * @return array<string, mixed>
     */
    private function payload(array $overrides = []): array
    {
        return [
            'project_id' => $this->project->id,
            'name' => 'Escalate urgent bugs',
            'trigger' => 'task_created',
            'conditions' => [['field' => 'priority', 'operator' => 'is', 'value' => 'urgent']],
            'actions' => [['type' => 'set_priority', 'value' => 'high']],
            'enabled' => true,
            ...$overrides,
        ];
    }
}
