<?php

namespace Tests\Feature;

use App\Enums\Priority;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Events\TaskCreated;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\TaskTemplate;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskTemplateTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->member = $this->memberOf($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $template = TaskTemplate::factory()->for($this->project)->create();

        $this->get("/projects/{$this->project->id}/templates")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/templates", $this->payload())->assertRedirect('/login');
        $this->put("/templates/{$template->id}", $this->payload())->assertRedirect('/login');
        $this->delete("/templates/{$template->id}")->assertRedirect('/login');
        $this->post("/templates/{$template->id}/tasks")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_templates_by_name_with_the_project_labels(): void
    {
        $label = Label::factory()->for($this->project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $release = TaskTemplate::factory()->for($this->project)->create(['name' => 'Release', 'label_ids' => [$label->id], 'checklist' => ['Tag', 'Deploy']]);
        $bug = TaskTemplate::factory()->for($this->project)->create(['name' => 'Bug report']);
        TaskTemplate::factory()->create();

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->get("/projects/{$this->project->id}/templates")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Templates/Index')
                ->where('project.id', $this->project->id)
                ->has('templates', 2)
                ->where('templates.0.id', $bug->id)
                ->where('templates.1.id', $release->id)
                ->where('templates.1.label_ids', [$label->id])
                ->where('templates.1.checklist', ['Tag', 'Deploy'])
                ->where('templates.1.priority', 'none')
                ->where('labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']]));
    }

    #[Test]
    public function templates_of_hidden_projects_are_not_found(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);

        $this->actingAs($this->member)->get("/projects/{$private->id}/templates")->assertNotFound();
        $this->actingAs(User::factory()->create())->get("/projects/{$this->project->id}/templates")->assertNotFound();
    }

    #[Test]
    public function members_can_create_templates(): void
    {
        $label = Label::factory()->for($this->project)->create();

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/templates", $this->payload([
                'priority' => 'high',
                'estimate_minutes' => 60,
                'label_ids' => [$label->id],
                'checklist' => ['Reproduce', 'Fix', 'Test'],
            ]))
            ->assertRedirect("/projects/{$this->project->id}/templates")
            ->assertSessionHas('success');

        $template = TaskTemplate::sole();
        $this->assertSame('Bug fix', $template->name);
        $this->assertSame('Fix the bug', $template->title);
        $this->assertSame(Priority::High, $template->priority);
        $this->assertSame(60, $template->estimate_minutes);
        $this->assertSame([$label->id], $template->label_ids);
        $this->assertSame(['Reproduce', 'Fix', 'Test'], $template->checklist);
    }

    #[Test]
    public function missing_lists_and_priority_get_defaults(): void
    {
        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/templates", ['name' => 'Plain', 'title' => 'Plain task'])
            ->assertSessionHasNoErrors();

        $template = TaskTemplate::sole();
        $this->assertSame(Priority::None, $template->priority);
        $this->assertSame([], $template->label_ids);
        $this->assertSame([], $template->checklist);
    }

    #[Test]
    public function store_validates_input(): void
    {
        TaskTemplate::factory()->for($this->project)->create(['name' => 'Taken']);
        $foreignLabel = Label::factory()->create();

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}/templates")
            ->post("/projects/{$this->project->id}/templates", [
                'name' => 'Taken',
                'title' => '',
                'priority' => 'asap',
                'estimate_minutes' => 100001,
                'label_ids' => [$foreignLabel->id],
                'checklist' => ['ok', str_repeat('a', 501), ''],
            ])
            ->assertRedirect("/projects/{$this->project->id}/templates")
            ->assertSessionHasErrors(['name', 'title', 'priority', 'estimate_minutes', 'label_ids', 'checklist.1', 'checklist.2']);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/templates", $this->payload([
                'name' => str_repeat('n', 51),
                'title' => str_repeat('t', 201),
                'checklist' => array_fill(0, 51, 'Step'),
            ]))
            ->assertSessionHasErrors(['name', 'title', 'checklist']);

        $this->assertSame(1, TaskTemplate::count());
    }

    #[Test]
    public function members_can_update_templates(): void
    {
        $template = TaskTemplate::factory()->for($this->project)->create(['name' => 'Bug fix', 'checklist' => ['Old']]);
        TaskTemplate::factory()->for($this->project)->create(['name' => 'Taken']);

        $this->actingAs($this->member)
            ->put("/templates/{$template->id}", $this->payload(['name' => 'Taken']))
            ->assertSessionHasErrors('name');

        $this->actingAs($this->member)
            ->put("/templates/{$template->id}", $this->payload(['checklist' => ['New']]))
            ->assertRedirect("/projects/{$this->project->id}/templates")
            ->assertSessionHas('success');

        $this->assertSame(['New'], $template->fresh()->checklist);
    }

    #[Test]
    public function members_can_delete_templates(): void
    {
        $template = TaskTemplate::factory()->for($this->project)->create();

        $this->actingAs($this->member)
            ->delete("/templates/{$template->id}")
            ->assertRedirect("/projects/{$this->project->id}/templates")
            ->assertSessionHas('success');

        $this->assertModelMissing($template);
    }

    #[Test]
    public function writing_templates_needs_member_access_to_an_active_project(): void
    {
        $template = TaskTemplate::factory()->for($this->project)->create();
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        foreach ([[$guest, 403], [$outsider, 404]] as [$user, $status]) {
            $this->actingAs($user)->post("/projects/{$this->project->id}/templates", $this->payload())->assertStatus($status);
            $this->actingAs($user)->put("/templates/{$template->id}", $this->payload())->assertStatus($status);
            $this->actingAs($user)->delete("/templates/{$template->id}")->assertStatus($status);
            $this->actingAs($user)->post("/templates/{$template->id}/tasks")->assertStatus($status);
        }

        $this->project->update(['archived_at' => now()]);
        $this->actingAs($this->member)->post("/templates/{$template->id}/tasks")->assertForbidden();

        $this->assertModelExists($template);
        $this->assertSame(0, Task::count());
    }

    #[Test]
    public function a_task_can_be_created_from_a_template(): void
    {
        Event::fake([TaskCreated::class]);
        $bug = Label::factory()->for($this->project)->create(['name' => 'bug']);
        $gone = Label::factory()->for($this->project)->create();
        $template = TaskTemplate::factory()->for($this->project)->create([
            'name' => 'Bug fix',
            'title' => 'Fix: something',
            'description' => 'Steps to reproduce',
            'priority' => Priority::High,
            'estimate_minutes' => 45,
            'label_ids' => [$bug->id, $gone->id],
            'checklist' => ['Reproduce', 'Fix'],
        ]);
        $gone->delete();
        $this->taskIn($this->project);

        $response = $this->actingAs($this->member)->post("/templates/{$template->id}/tasks");

        $task = Task::query()->latest('id')->firstOrFail();
        $response->assertRedirect("/tasks/{$task->id}")->assertSessionHas('success');
        $this->assertSame('Fix: something', $task->title);
        $this->assertSame('Steps to reproduce', $task->description);
        $this->assertSame(Priority::High, $task->priority);
        $this->assertSame(45, $task->estimate_minutes);
        $this->assertSame($this->member->id, $task->reporter_id);
        $this->assertSame($this->project->columns()->firstOrFail()->id, $task->column_id);
        $this->assertSame(1, $task->position);
        $this->assertSame([$bug->id], $task->labels->modelKeys());
        $this->assertSame([['Reproduce', 0, false], ['Fix', 1, false]], $task->checklistItems
            ->map(fn ($item) => [$item->body, $item->position, $item->is_done])->all());
        Event::assertDispatched(TaskCreated::class, fn (TaskCreated $event) => $event->task->is($task));
    }

    #[Test]
    public function the_wip_limit_applies_to_tasks_from_templates(): void
    {
        $template = TaskTemplate::factory()->for($this->project)->create();
        $this->project->columns()->firstOrFail()->update(['wip_limit' => 1]);
        $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}/templates")
            ->post("/templates/{$template->id}/tasks")
            ->assertRedirect("/projects/{$this->project->id}/templates")
            ->assertSessionHasErrors('column_id');

        $this->assertSame(1, Task::count());
    }

    /**
     * @param  array<string, mixed>  $overrides
     * @return array<string, mixed>
     */
    private function payload(array $overrides = []): array
    {
        return [
            'name' => 'Bug fix',
            'title' => 'Fix the bug',
            'description' => null,
            'priority' => 'none',
            'estimate_minutes' => null,
            'label_ids' => [],
            'checklist' => [],
            ...$overrides,
        ];
    }
}
