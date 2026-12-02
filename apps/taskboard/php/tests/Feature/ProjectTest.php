<?php

namespace Tests\Feature;

use App\Enums\Priority;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\Comment;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\ProjectMember;
use App\Models\Task;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class ProjectTest extends TestCase
{
    private Organization $organization;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
    }

    /**
     * @return array<string, mixed>
     */
    private function payload(array $overrides = []): array
    {
        return [
            'key' => 'web',
            'name' => 'Website',
            'description' => null,
            'visibility' => 'organization',
            'lead_id' => null,
            ...$overrides,
        ];
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $project = $this->projectIn($this->organization);
        $org = $this->organization->id;

        $this->get("/organizations/{$org}/projects")->assertRedirect('/login');
        $this->get("/organizations/{$org}/projects/create")->assertRedirect('/login');
        $this->post("/organizations/{$org}/projects", $this->payload())->assertRedirect('/login');
        $this->get("/projects/{$project->id}")->assertRedirect('/login');
        $this->get("/projects/{$project->id}/edit")->assertRedirect('/login');
        $this->put("/projects/{$project->id}", $this->payload())->assertRedirect('/login');
        $this->delete("/projects/{$project->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_visible_active_projects(): void
    {
        $member = $this->memberOf($this->organization);
        $lead = $this->memberOf($this->organization);
        $this->projectIn($this->organization, ['name' => 'Beta', 'lead_id' => $lead->id]);
        $this->projectIn($this->organization, ['name' => 'Alpha']);
        $this->projectIn($this->organization, ['name' => 'Hidden', 'visibility' => Visibility::Private]);
        $this->projectIn($this->organization, ['name' => 'Old', 'archived_at' => now()]);
        $joined = $this->projectIn($this->organization, ['name' => 'Joined', 'visibility' => Visibility::Private]);
        ProjectMember::factory()->for($joined)->for($member)->create();
        $this->projectIn(Organization::factory()->create(), ['name' => 'Elsewhere']);

        $this->actingAs($member)
            ->get("/organizations/{$this->organization->id}/projects")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Projects/Index')
                ->where('organization.id', $this->organization->id)
                ->where('archived', false)
                ->has('projects', 3)
                ->where('projects.0.name', 'Alpha')
                ->where('projects.0.lead', null)
                ->where('projects.0.open_tasks_count', 0)
                ->where('projects.1.name', 'Beta')
                ->where('projects.1.lead', ['id' => $lead->id, 'name' => $lead->name])
                ->where('projects.2.name', 'Joined'));
    }

    #[Test]
    public function admins_see_private_projects_and_can_filter_archived(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $this->projectIn($this->organization, ['name' => 'Secret', 'visibility' => Visibility::Private]);
        $this->projectIn($this->organization, ['name' => 'Old', 'archived_at' => now()]);

        $this->actingAs($admin)
            ->get("/organizations/{$this->organization->id}/projects")
            ->assertInertia(fn (Assert $page) => $page->has('projects', 1)->where('projects.0.name', 'Secret'));

        $this->actingAs($admin)
            ->get("/organizations/{$this->organization->id}/projects?archived=1")
            ->assertInertia(fn (Assert $page) => $page
                ->where('archived', true)
                ->has('projects', 1)
                ->where('projects.0.name', 'Old'));
    }

    #[Test]
    public function index_hides_other_organizations(): void
    {
        $this->actingAs(User::factory()->create())
            ->get("/organizations/{$this->organization->id}/projects")
            ->assertNotFound();
    }

    #[Test]
    public function create_page_lists_organization_members(): void
    {
        $member = $this->memberOf($this->organization, attributes: ['name' => 'Bob']);
        $guest = $this->memberOf($this->organization, Role::Guest, ['name' => 'Ann']);

        $this->actingAs($member)
            ->get("/organizations/{$this->organization->id}/projects/create")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Projects/Create')
                ->where('organization.id', $this->organization->id)
                ->where('members', [
                    ['id' => $guest->id, 'name' => 'Ann'],
                    ['id' => $member->id, 'name' => 'Bob'],
                ]));
    }

    #[Test]
    public function guests_cannot_create_projects(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest);

        $this->actingAs($guest)->get("/organizations/{$this->organization->id}/projects/create")->assertForbidden();
        $this->actingAs($guest)->post("/organizations/{$this->organization->id}/projects", $this->payload())->assertForbidden();

        $outsider = User::factory()->create();
        $this->actingAs($outsider)->post("/organizations/{$this->organization->id}/projects", $this->payload())->assertNotFound();

        $this->assertDatabaseCount('projects', 0);
    }

    #[Test]
    public function members_can_create_a_project_with_default_columns(): void
    {
        $member = $this->memberOf($this->organization);

        $response = $this->actingAs($member)->post("/organizations/{$this->organization->id}/projects", $this->payload([
            'description' => 'Marketing site',
        ]));

        $project = Project::sole();
        $response->assertRedirect("/projects/{$project->id}")->assertSessionHas('success');
        $this->assertSame('WEB', $project->key);
        $this->assertSame('Marketing site', $project->description);
        $this->assertSame($member->id, $project->lead_id);
        $this->assertSame(1, $project->next_task_number);
        $this->assertSame(
            [['To Do', 0, false], ['In Progress', 1, false], ['Done', 2, true]],
            $project->columns->map(fn ($column) => [$column->name, $column->position, $column->is_done])->all(),
        );
        $this->assertDatabaseCount('project_members', 0);
    }

    #[Test]
    public function private_projects_include_the_creator_as_a_member(): void
    {
        $member = $this->memberOf($this->organization);
        $lead = $this->memberOf($this->organization, Role::Admin);

        $this->actingAs($member)->post("/organizations/{$this->organization->id}/projects", $this->payload([
            'visibility' => 'private',
            'lead_id' => $lead->id,
        ]));

        $project = Project::sole();
        $this->assertSame(Visibility::Private, $project->visibility);
        $this->assertSame($lead->id, $project->lead_id);
        $this->assertTrue($project->hasMember($member));
    }

    #[Test]
    public function store_validates_input(): void
    {
        $member = $this->memberOf($this->organization);
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();
        $this->projectIn($this->organization, ['key' => 'WEB']);

        $this->actingAs($member)
            ->from("/organizations/{$this->organization->id}/projects/create")
            ->post("/organizations/{$this->organization->id}/projects", $this->payload(['key' => 'web']))
            ->assertRedirect("/organizations/{$this->organization->id}/projects/create")
            ->assertSessionHasErrors('key');

        $this->actingAs($member)
            ->post("/organizations/{$this->organization->id}/projects", [
                'key' => 'W1',
                'name' => '',
                'description' => str_repeat('a', 5001),
                'visibility' => 'public',
                'lead_id' => $guest->id,
            ])
            ->assertSessionHasErrors(['key', 'name', 'description', 'visibility', 'lead_id']);

        $this->actingAs($member)
            ->post("/organizations/{$this->organization->id}/projects", $this->payload(['key' => 'TOOLONG', 'lead_id' => $outsider->id]))
            ->assertSessionHasErrors(['key', 'lead_id']);

        $this->assertDatabaseCount('projects', 1);
    }

    #[Test]
    public function the_same_key_can_be_used_in_another_organization(): void
    {
        $this->projectIn(Organization::factory()->create(), ['key' => 'WEB']);

        $this->actingAs($this->memberOf($this->organization))
            ->post("/organizations/{$this->organization->id}/projects", $this->payload())
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function show_renders_the_board(): void
    {
        $member = $this->memberOf($this->organization);
        $assignee = $this->memberOf($this->organization);
        $project = $this->projectIn($this->organization, ['key' => 'WEB']);
        [$todo, $doing] = $project->columns;
        $label = Label::factory()->for($project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $second = Task::factory()->for($todo)->create(['position' => 1, 'title' => 'Second']);
        $first = Task::factory()->for($todo)->create([
            'position' => 0,
            'title' => 'First',
            'assignee_id' => $assignee->id,
            'priority' => Priority::High,
            'due_on' => '2026-12-24',
        ]);
        $first->labels()->attach($label);
        Task::factory()->for($todo)->create(['parent_id' => $first->id, 'position' => 2]);
        Comment::factory()->for($first)->create();

        $this->actingAs($member)
            ->get("/projects/{$project->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Projects/Show')
                ->where('project.id', $project->id)
                ->where('project.key', 'WEB')
                ->where('project.organization', ['id' => $this->organization->id, 'name' => $this->organization->name])
                ->has('columns', 3)
                ->where('columns.0.name', 'To Do')
                ->where('columns.2.is_done', true)
                ->has('columns.0.tasks', 3)
                ->has('columns.1.tasks', 0)
                ->has('columns.0.tasks.0', fn (Assert $task) => $task
                    ->where('id', $first->id)
                    ->where('key', 'WEB-'.$first->number)
                    ->where('title', 'First')
                    ->where('priority', 'high')
                    ->where('column_id', $todo->id)
                    ->where('assignee', ['id' => $assignee->id, 'name' => $assignee->name])
                    ->where('due_on', '2026-12-24')
                    ->where('position', 0)
                    ->where('completed_at', null)
                    ->where('parent_id', null)
                    ->where('milestone_id', null)
                    ->where('labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']])
                    ->where('subtasks_count', 1)
                    ->where('comments_count', 1)
                    ->has('number'))
                ->where('columns.0.tasks.1.id', $second->id)
                ->where('labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']])
                ->has('members', 2)
                ->where('can', ['update' => true, 'manage' => false]));

        $this->assertNotNull($doing);
    }

    #[Test]
    public function the_lead_can_manage_and_guests_can_only_view(): void
    {
        $lead = $this->memberOf($this->organization);
        $guest = $this->memberOf($this->organization, Role::Guest);
        $project = $this->projectIn($this->organization, ['lead_id' => $lead->id]);

        $this->actingAs($lead)->get("/projects/{$project->id}")
            ->assertInertia(fn (Assert $page) => $page->where('can', ['update' => true, 'manage' => true]));

        $this->actingAs($guest)->get("/projects/{$project->id}")
            ->assertInertia(fn (Assert $page) => $page->where('can', ['update' => false, 'manage' => false]));
    }

    #[Test]
    public function private_projects_are_hidden_from_non_members(): void
    {
        $project = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $member = $this->memberOf($this->organization);
        $joined = $this->memberOf($this->organization, Role::Guest);
        ProjectMember::factory()->for($project)->for($joined)->create();

        $this->actingAs($member)->get("/projects/{$project->id}")->assertNotFound();
        $this->actingAs(User::factory()->create())->get("/projects/{$project->id}")->assertNotFound();
        $this->actingAs($joined)->get("/projects/{$project->id}")->assertOk();
        $this->actingAs($this->memberOf($this->organization, Role::Admin))->get("/projects/{$project->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->has('members', 2)
                ->where('can.manage', true));
    }

    #[Test]
    public function edit_is_for_project_managers(): void
    {
        $lead = $this->memberOf($this->organization);
        $project = $this->projectIn($this->organization, ['lead_id' => $lead->id]);

        $this->actingAs($this->memberOf($this->organization))->get("/projects/{$project->id}/edit")->assertForbidden();
        $this->actingAs(User::factory()->create())->get("/projects/{$project->id}/edit")->assertNotFound();

        $this->actingAs($lead)->get("/projects/{$project->id}/edit")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Projects/Edit')
                ->where('project.id', $project->id)
                ->has('members', 2));
    }

    #[Test]
    public function managers_can_update_a_project_but_not_its_key(): void
    {
        $admin = $this->memberOf($this->organization, Role::Admin);
        $project = $this->projectIn($this->organization, ['key' => 'WEB']);

        $this->actingAs($admin)
            ->put("/projects/{$project->id}", $this->payload([
                'key' => 'NEW',
                'name' => 'Renamed',
                'description' => 'Now with docs',
                'visibility' => 'private',
                'lead_id' => $admin->id,
            ]))
            ->assertRedirect("/projects/{$project->id}")
            ->assertSessionHas('success');

        $project->refresh();
        $this->assertSame('WEB', $project->key);
        $this->assertSame('Renamed', $project->name);
        $this->assertSame('Now with docs', $project->description);
        $this->assertSame(Visibility::Private, $project->visibility);
        $this->assertSame($admin->id, $project->lead_id);
    }

    #[Test]
    public function update_is_denied_to_members_and_outsiders(): void
    {
        $project = $this->projectIn($this->organization);

        $this->actingAs($this->memberOf($this->organization))->put("/projects/{$project->id}", $this->payload())->assertForbidden();
        $this->actingAs(User::factory()->create())->put("/projects/{$project->id}", $this->payload())->assertNotFound();
    }

    #[Test]
    public function update_validates_input(): void
    {
        $project = $this->projectIn($this->organization);

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->from("/projects/{$project->id}/edit")
            ->put("/projects/{$project->id}", ['name' => '', 'visibility' => 'nope', 'lead_id' => 999999])
            ->assertRedirect("/projects/{$project->id}/edit")
            ->assertSessionHasErrors(['name', 'visibility', 'lead_id']);
    }

    #[Test]
    public function organization_admins_can_delete_projects(): void
    {
        $lead = $this->memberOf($this->organization);
        $project = $this->projectIn($this->organization, ['lead_id' => $lead->id]);
        Task::factory()->for($project->columns->first())->create();

        $this->actingAs($lead)->delete("/projects/{$project->id}")->assertForbidden();
        $this->actingAs(User::factory()->create())->delete("/projects/{$project->id}")->assertNotFound();

        $this->actingAs($this->memberOf($this->organization, Role::Admin))
            ->delete("/projects/{$project->id}")
            ->assertRedirect("/organizations/{$this->organization->id}/projects")
            ->assertSessionHas('success');

        $this->assertModelMissing($project);
        $this->assertDatabaseCount('tasks', 0);
    }
}
