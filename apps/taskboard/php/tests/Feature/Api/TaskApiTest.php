<?php

namespace Tests\Feature\Api;

use App\Enums\Priority;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Events\TaskCreated;
use App\Events\TaskUpdated;
use App\Models\Label;
use App\Models\Milestone;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskApiTest extends TestCase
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
    public function unauthenticated_requests_are_rejected(): void
    {
        $task = $this->taskIn($this->project);

        $this->getJson("/api/v1/projects/{$this->project->id}/tasks")->assertUnauthorized();
        $this->postJson("/api/v1/projects/{$this->project->id}/tasks", ['title' => 'New'])->assertUnauthorized();
        $this->getJson("/api/v1/tasks/{$task->id}")->assertUnauthorized();
        $this->patchJson("/api/v1/tasks/{$task->id}", ['title' => 'New'])->assertUnauthorized();
        $this->deleteJson("/api/v1/tasks/{$task->id}")->assertUnauthorized();
    }

    #[Test]
    public function index_filters_like_the_web_list(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $mine = $this->taskIn($this->project, ['assignee_id' => $this->member->id, 'title' => 'Mine']);
        $mine->labels()->attach($label);
        $this->taskIn($this->project, ['title' => 'Unassigned']);
        $this->taskIn($this->project, ['assignee_id' => $this->member->id, 'completed_at' => now()]);

        $this->withApiToken($this->member, ['read']);

        $this->getJson("/api/v1/projects/{$this->project->id}/tasks")
            ->assertOk()
            ->assertJsonPath('total', 2)
            ->assertJsonPath('data.0.title', 'Unassigned')
            ->assertJsonStructure(['data' => [['id', 'number', 'key', 'title', 'priority', 'column_id', 'assignee', 'due_on', 'position', 'completed_at', 'parent_id', 'milestone_id', 'labels', 'subtasks_count', 'comments_count']], 'links', 'per_page']);

        $this->getJson("/api/v1/projects/{$this->project->id}/tasks?assignee=me&label={$label->id}")
            ->assertJsonPath('total', 1)
            ->assertJsonPath('data.0.id', $mine->id)
            ->assertJsonPath('data.0.key', "WEB-{$mine->number}");

        $this->getJson("/api/v1/projects/{$this->project->id}/tasks?status=all")->assertJsonPath('total', 3);
    }

    #[Test]
    public function store_creates_a_task_like_the_web_form(): void
    {
        Event::fake([TaskCreated::class]);
        $label = Label::factory()->for($this->project)->create();
        $milestone = Milestone::factory()->for($this->project)->create();

        $response = $this->withApiToken($this->member)
            ->postJson("/api/v1/projects/{$this->project->id}/tasks", [
                'title' => 'From the API',
                'priority' => 'high',
                'label_ids' => [$label->id],
                'milestone_id' => $milestone->id,
            ])
            ->assertCreated()
            ->assertJsonPath('data.title', 'From the API')
            ->assertJsonPath('data.priority', 'high')
            ->assertJsonPath('data.milestone_id', $milestone->id)
            ->assertJsonPath('data.labels.0.id', $label->id);

        $task = Task::sole();
        $response->assertJsonPath('data.id', $task->id)->assertJsonPath('data.key', "WEB-{$task->number}");
        $this->assertSame($this->member->id, $task->reporter_id);
        $this->assertTrue($task->watchers()->whereKey($this->member->id)->exists());
        Event::assertDispatched(TaskCreated::class);
    }

    #[Test]
    public function store_reports_validation_errors_as_json(): void
    {
        $this->withApiToken($this->member)
            ->postJson("/api/v1/projects/{$this->project->id}/tasks", ['title' => '', 'priority' => 'asap', 'estimate_minutes' => 0])
            ->assertUnprocessable()
            ->assertJsonValidationErrors(['title', 'priority', 'estimate_minutes'])
            ->assertJsonStructure(['message', 'errors' => ['title']]);

        $this->assertSame(0, Task::count());
    }

    #[Test]
    public function store_enforces_the_wip_limit(): void
    {
        $column = $this->project->columns()->firstOrFail();
        $column->update(['wip_limit' => 1]);
        $this->taskIn($this->project);

        $this->withApiToken($this->member)
            ->postJson("/api/v1/projects/{$this->project->id}/tasks", ['title' => 'Too many'])
            ->assertUnprocessable()
            ->assertJsonValidationErrors('column_id');
    }

    #[Test]
    public function show_returns_the_task_detail(): void
    {
        $task = $this->taskIn($this->project, ['title' => 'Detailed', 'reporter_id' => $this->member->id, 'estimate_minutes' => 30]);

        $this->withApiToken($this->member, ['read'])
            ->getJson("/api/v1/tasks/{$task->id}")
            ->assertOk()
            ->assertJsonPath('data.id', $task->id)
            ->assertJsonPath('data.estimate_minutes', 30)
            ->assertJsonPath('data.reporter', $this->member->toRef())
            ->assertJsonPath('data.column.name', 'To Do')
            ->assertJsonPath('data.parent', null)
            ->assertJsonPath('data.recurrence', 'none');
    }

    #[Test]
    public function update_changes_only_the_fields_sent(): void
    {
        Event::fake([TaskUpdated::class]);
        $task = $this->taskIn($this->project, ['title' => 'Old', 'description' => 'Keep me', 'priority' => Priority::High, 'due_on' => '2026-12-24']);

        $this->withApiToken($this->member)
            ->patchJson("/api/v1/tasks/{$task->id}", ['title' => 'New', 'due_on' => null])
            ->assertOk()
            ->assertJsonPath('data.title', 'New')
            ->assertJsonPath('data.description', 'Keep me')
            ->assertJsonPath('data.priority', 'high')
            ->assertJsonPath('data.due_on', null);

        Event::assertDispatched(TaskUpdated::class, fn (TaskUpdated $event) => array_keys($event->changes) === ['title', 'due_on']);

        $this->patchJson("/api/v1/tasks/{$task->id}", ['priority' => null])->assertJsonPath('data.priority', 'none');
        $this->patchJson("/api/v1/tasks/{$task->id}", ['title' => null, 'milestone_id' => 999999])
            ->assertUnprocessable()
            ->assertJsonValidationErrors(['title', 'milestone_id']);
    }

    #[Test]
    public function destroy_deletes_the_task(): void
    {
        $task = $this->taskIn($this->project);

        $this->withApiToken($this->member)->deleteJson("/api/v1/tasks/{$task->id}")->assertNoContent();

        $this->assertModelMissing($task);
    }

    #[Test]
    public function permissions_follow_the_web_rules_for_the_token_owner(): void
    {
        $task = $this->taskIn($this->project);
        $guest = $this->memberOf($this->organization, Role::Guest);
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $hidden = $this->taskIn($private);

        $this->withApiToken($guest);
        $this->getJson("/api/v1/tasks/{$task->id}")->assertOk();
        $this->postJson("/api/v1/projects/{$this->project->id}/tasks", ['title' => 'New'])->assertForbidden();
        $this->patchJson("/api/v1/tasks/{$task->id}", ['title' => 'New'])->assertForbidden();
        $this->deleteJson("/api/v1/tasks/{$task->id}")->assertForbidden();

        $this->withApiToken($this->member);
        $this->getJson("/api/v1/projects/{$private->id}/tasks")->assertNotFound();
        $this->getJson("/api/v1/tasks/{$hidden->id}")->assertNotFound();
        $this->patchJson("/api/v1/tasks/{$hidden->id}", ['title' => 'New'])->assertNotFound();

        $this->project->update(['archived_at' => now()]);
        $this->patchJson("/api/v1/tasks/{$task->id}", ['title' => 'New'])->assertForbidden();

        $this->assertModelExists($task);
    }
}
