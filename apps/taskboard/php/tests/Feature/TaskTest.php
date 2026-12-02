<?php

namespace Tests\Feature;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Events\TaskAssigned;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskUpdated;
use App\Models\Attachment;
use App\Models\Comment;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\SavedFilter;
use App\Models\Task;
use App\Models\TimeEntry;
use App\Models\User;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->member = $this->memberOf($this->organization, attributes: ['name' => 'Mia Member']);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $task = $this->taskIn($this->project);

        $this->get("/projects/{$this->project->id}/tasks")->assertRedirect('/login');
        $this->get("/projects/{$this->project->id}/tasks/create")->assertRedirect('/login');
        $this->post("/projects/{$this->project->id}/tasks", ['title' => 'x'])->assertRedirect('/login');
        $this->get("/tasks/{$task->id}")->assertRedirect('/login');
        $this->get("/tasks/{$task->id}/edit")->assertRedirect('/login');
        $this->put("/tasks/{$task->id}", ['title' => 'x'])->assertRedirect('/login');
        $this->delete("/tasks/{$task->id}")->assertRedirect('/login');
    }

    #[Test]
    public function index_lists_open_tasks_newest_first(): void
    {
        $older = $this->taskIn($this->project, ['title' => 'Older']);
        $newer = $this->taskIn($this->project, ['title' => 'Newer']);
        $this->taskIn($this->project, ['title' => 'Finished', 'completed_at' => now()]);
        $saved = SavedFilter::factory()->for($this->project)->for($this->member)->create(['name' => 'Mine']);
        SavedFilter::factory()->for($this->project)->create();

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->get("/projects/{$this->project->id}/tasks")
            ->assertOk();

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/tasks")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tasks/Index')
                ->where('project.id', $this->project->id)
                ->where('filters', [])
                ->where('tasks.total', 2)
                ->where('tasks.per_page', 25)
                ->where('tasks.current_page', 1)
                ->has('tasks.links')
                ->where('tasks.data.0.id', $newer->id)
                ->where('tasks.data.0.key', "WEB-{$newer->number}")
                ->where('tasks.data.1.id', $older->id)
                ->where('members', [['id' => $this->member->id, 'name' => 'Mia Member']])
                ->has('labels', 0)
                ->has('saved_filters', 1)
                ->where('saved_filters.0.id', $saved->id));
    }

    #[Test]
    public function index_filters_by_assignee_label_priority_and_keyword(): void
    {
        $other = $this->memberOf($this->organization);
        $label = Label::factory()->for($this->project)->create();
        $mine = $this->taskIn($this->project, ['assignee_id' => $this->member->id, 'title' => 'Fix LOGIN form']);
        $theirs = $this->taskIn($this->project, ['assignee_id' => $other->id, 'priority' => Priority::Urgent, 'description' => 'the login page 100%']);
        $nobody = $this->taskIn($this->project);
        $nobody->labels()->attach($label);

        $this->assertFiltered(['assignee' => 'me'], [$mine]);
        $this->assertFiltered(['assignee' => (string) $other->id], [$theirs]);
        $this->assertFiltered(['assignee' => 'none'], [$nobody]);
        $this->assertFiltered(['label' => (string) $label->id], [$nobody]);
        $this->assertFiltered(['priority' => 'urgent'], [$theirs]);
        $this->assertFiltered(['q' => 'login'], [$theirs, $mine]);
        $this->assertFiltered(['q' => '100%'], [$theirs]);
        $this->assertFiltered(['q' => '_'], []);
    }

    #[Test]
    public function index_filters_by_due_date_in_the_users_timezone(): void
    {
        Carbon::setTestNow('2026-12-02 20:00:00');
        $this->member->update(['timezone' => 'Asia/Tokyo']);

        $overdue = $this->taskIn($this->project, ['due_on' => '2026-12-02']);
        $today = $this->taskIn($this->project, ['due_on' => '2026-12-03']);
        $sunday = $this->taskIn($this->project, ['due_on' => '2026-12-06']);
        $this->taskIn($this->project, ['due_on' => '2026-12-07']);
        $undated = $this->taskIn($this->project);

        $this->assertFiltered(['due' => 'overdue'], [$overdue]);
        $this->assertFiltered(['due' => 'today'], [$today]);
        $this->assertFiltered(['due' => 'week'], [$sunday, $today]);
        $this->assertFiltered(['due' => 'none'], [$undated]);
    }

    #[Test]
    public function index_filters_by_status_and_paginates(): void
    {
        $done = $this->taskIn($this->project, ['completed_at' => now()]);
        Task::factory()->for($this->project->columns->first())->count(25)->create();

        $this->assertFiltered(['status' => 'done'], [$done]);

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/tasks?status=all&page=2")
            ->assertInertia(fn (Assert $page) => $page
                ->where('filters.status', 'all')
                ->where('tasks.total', 26)
                ->where('tasks.last_page', 2)
                ->has('tasks.data', 1)
                ->where('tasks.data.0.id', $done->id));
    }

    #[Test]
    public function index_hides_private_and_foreign_projects(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);

        $this->actingAs($this->member)->get("/projects/{$private->id}/tasks")->assertNotFound();
        $this->actingAs(User::factory()->create())->get("/projects/{$this->project->id}/tasks")->assertNotFound();
    }

    #[Test]
    public function create_page_renders_for_members(): void
    {
        Label::factory()->for($this->project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $this->memberOf($this->organization, Role::Guest);

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/tasks/create")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tasks/Create')
                ->where('project.id', $this->project->id)
                ->has('columns', 3)
                ->has('columns.0', fn (Assert $column) => $column->where('name', 'To Do')->etc())
                ->where('members', [['id' => $this->member->id, 'name' => 'Mia Member']])
                ->where('labels.0.name', 'bug'));
    }

    #[Test]
    public function guests_cannot_create_tasks(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest);

        $this->actingAs($guest)->get("/projects/{$this->project->id}/tasks/create")->assertForbidden();
        $this->actingAs($guest)->post("/projects/{$this->project->id}/tasks", ['title' => 'Nope'])->assertForbidden();
        $this->actingAs(User::factory()->create())->post("/projects/{$this->project->id}/tasks", ['title' => 'Nope'])->assertNotFound();

        $archived = $this->projectIn($this->organization, ['archived_at' => now()]);
        $this->actingAs($this->member)->post("/projects/{$archived->id}/tasks", ['title' => 'Nope'])->assertForbidden();

        $this->assertDatabaseCount('tasks', 0);
    }

    #[Test]
    public function members_can_create_a_task(): void
    {
        Event::fake();
        $assignee = $this->memberOf($this->organization);
        $label = Label::factory()->for($this->project)->create();
        $doing = $this->project->columns()->firstWhere('name', 'In Progress');
        $this->taskIn($this->project, column: $doing);

        $response = $this->actingAs($this->member)->post("/projects/{$this->project->id}/tasks", [
            'title' => 'Write docs',
            'description' => 'All of them',
            'column_id' => $doing->id,
            'priority' => 'high',
            'assignee_id' => $assignee->id,
            'due_on' => '2026-12-24',
            'estimate_minutes' => 90,
            'recurrence' => 'weekly',
            'label_ids' => [$label->id],
        ]);

        $task = Task::latest('id')->first();
        $response->assertRedirect("/tasks/{$task->id}")->assertSessionHas('success');
        $this->assertSame(2, $task->number);
        $this->assertSame($doing->id, $task->column_id);
        $this->assertSame(1, $task->position);
        $this->assertSame(Priority::High, $task->priority);
        $this->assertSame(Recurrence::Weekly, $task->recurrence);
        $this->assertSame('2026-12-24', $task->due_on->toDateString());
        $this->assertSame(90, $task->estimate_minutes);
        $this->assertSame($this->member->id, $task->reporter_id);
        $this->assertSame([$label->id], $task->labels->modelKeys());
        $this->assertSame([$this->member->id], $task->watchers->modelKeys());
        $this->assertSame(3, $this->project->fresh()->next_task_number);

        Event::assertDispatched(TaskCreated::class, fn (TaskCreated $event) => $event->task->is($task) && $event->actor->is($this->member));
        Event::assertDispatched(TaskAssigned::class, fn (TaskAssigned $event) => $event->fromUserId === null && $event->toUserId === $assignee->id);
    }

    #[Test]
    public function defaults_put_the_task_last_in_the_first_column(): void
    {
        Event::fake();
        $todo = $this->project->columns->first();
        $this->taskIn($this->project);

        $this->actingAs($this->member)->post("/projects/{$this->project->id}/tasks", [
            'title' => 'Plain',
            'description' => null,
            'column_id' => null,
            'priority' => null,
            'assignee_id' => $this->member->id,
            'recurrence' => null,
        ]);

        $task = Task::firstWhere('title', 'Plain');
        $this->assertSame($todo->id, $task->column_id);
        $this->assertSame(1, $task->position);
        $this->assertSame(Priority::None, $task->priority);
        $this->assertSame(Recurrence::None, $task->recurrence);
        Event::assertDispatched(TaskCreated::class);
        Event::assertNotDispatched(TaskAssigned::class);
    }

    #[Test]
    public function tasks_created_in_a_done_column_start_completed(): void
    {
        Event::fake();
        $done = $this->project->columns->last();

        $this->actingAs($this->member)->post("/projects/{$this->project->id}/tasks", [
            'title' => 'Already shipped',
            'column_id' => $done->id,
            'recurrence' => 'daily',
        ])->assertSessionHasNoErrors();

        $this->assertNotNull(Task::sole()->completed_at);
        Event::assertNotDispatched(TaskCompleted::class);
    }

    #[Test]
    public function store_validates_input(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest);
        $foreignColumn = $this->projectIn($this->organization)->columns->first();
        $foreignLabel = Label::factory()->create();

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}/tasks/create")
            ->post("/projects/{$this->project->id}/tasks", [
                'title' => str_repeat('a', 201),
                'description' => str_repeat('a', 20001),
                'column_id' => $foreignColumn->id,
                'priority' => 'critical',
                'assignee_id' => $guest->id,
                'due_on' => 'someday',
                'estimate_minutes' => 0,
                'recurrence' => 'yearly',
                'label_ids' => [$foreignLabel->id],
            ])
            ->assertRedirect("/projects/{$this->project->id}/tasks/create")
            ->assertSessionHasErrors(['title', 'description', 'column_id', 'priority', 'assignee_id', 'due_on', 'estimate_minutes', 'recurrence', 'label_ids']);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/tasks", ['title' => '', 'estimate_minutes' => 100001])
            ->assertSessionHasErrors(['title', 'estimate_minutes']);

        $this->assertDatabaseCount('tasks', 0);
    }

    #[Test]
    public function assignees_must_be_able_to_see_the_project(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $private->members()->attach($this->member);
        $outsiderToProject = $this->memberOf($this->organization);

        $this->actingAs($this->member)
            ->post("/projects/{$private->id}/tasks", ['title' => 'Secret', 'assignee_id' => $outsiderToProject->id])
            ->assertSessionHasErrors('assignee_id');
    }

    #[Test]
    public function creating_into_a_full_column_fails(): void
    {
        $todo = $this->project->columns->first();
        $todo->update(['wip_limit' => 1]);
        $this->taskIn($this->project);
        $this->taskIn($this->project, ['completed_at' => now()]);

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}/tasks/create")
            ->post("/projects/{$this->project->id}/tasks", ['title' => 'One too many'])
            ->assertRedirect("/projects/{$this->project->id}/tasks/create")
            ->assertSessionHasErrors('column_id');

        $this->assertSame(2, Task::count());
        $this->assertSame(3, $this->project->fresh()->next_task_number);
    }

    #[Test]
    public function show_renders_the_task(): void
    {
        Storage::fake('local');
        $assignee = $this->memberOf($this->organization);
        $label = Label::factory()->for($this->project)->create(['name' => 'bug', 'color' => '#ff0000']);
        $parent = $this->taskIn($this->project, ['title' => 'Parent']);
        $task = $this->taskIn($this->project, [
            'title' => 'Child',
            'description' => 'Details',
            'parent_id' => $parent->id,
            'assignee_id' => $assignee->id,
            'reporter_id' => $this->member->id,
            'estimate_minutes' => 30,
            'recurrence' => Recurrence::Daily,
        ]);
        $task->labels()->attach($label);
        $task->watchers()->attach($this->member);
        $task->checklistItems()->create(['body' => 'Step one', 'position' => 0]);
        $mine = Comment::factory()->for($task)->for($this->member, 'author')->create(['body' => 'Mine']);
        Comment::factory()->for($task)->for($assignee, 'author')->create(['body' => 'Theirs']);
        Attachment::factory()->for($task)->for($assignee, 'uploader')->create(['filename' => 'spec.pdf']);
        TimeEntry::factory()->for($task)->create(['minutes' => 30]);
        TimeEntry::factory()->for($task)->create(['minutes' => 45]);

        $this->actingAs($this->member)
            ->get("/tasks/{$task->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tasks/Show')
                ->has('task', fn (Assert $json) => $json
                    ->where('id', $task->id)
                    ->where('key', "WEB-{$task->number}")
                    ->where('title', 'Child')
                    ->where('description', 'Details')
                    ->where('estimate_minutes', 30)
                    ->where('recurrence', 'daily')
                    ->where('reporter', ['id' => $this->member->id, 'name' => 'Mia Member'])
                    ->where('parent', ['id' => $parent->id, 'key' => "WEB-{$parent->number}", 'title' => 'Parent'])
                    ->where('column', ['id' => $task->column_id, 'name' => 'To Do'])
                    ->where('assignee', ['id' => $assignee->id, 'name' => $assignee->name])
                    ->where('labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']])
                    ->where('comments_count', 2)
                    ->etc())
                ->where('project', [
                    'id' => $this->project->id,
                    'key' => 'WEB',
                    'name' => $this->project->name,
                    'organization_id' => $this->organization->id,
                    'archived_at' => null,
                    'visibility' => 'organization',
                ])
                ->has('subtasks', 0)
                ->has('checklist_items', 1)
                ->where('checklist_items.0.body', 'Step one')
                ->has('comments', 2)
                ->where('comments.0.id', $mine->id)
                ->where('comments.0.user', ['id' => $this->member->id, 'name' => 'Mia Member'])
                ->where('comments.0.can_edit', true)
                ->where('comments.1.can_edit', false)
                ->has('attachments', 1)
                ->where('attachments.0.filename', 'spec.pdf')
                ->where('attachments.0.can_delete', false)
                ->where('time_total_minutes', 75)
                ->where('watchers', [['id' => $this->member->id, 'name' => 'Mia Member']])
                ->where('is_watching', true)
                ->where('labels', [['id' => $label->id, 'name' => 'bug', 'color' => '#ff0000']])
                ->has('columns', 3)
                ->has('members', 2)
                ->has('activities', 0)
                ->where('can', ['update' => true, 'comment' => true]));

        $this->actingAs($this->member)
            ->get("/tasks/{$parent->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->where('task.subtasks_count', 1)
                ->has('subtasks', 1)
                ->where('subtasks.0.id', $task->id)
                ->where('is_watching', false));
    }

    #[Test]
    public function guests_see_tasks_read_only_except_for_comments(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->get("/tasks/{$task->id}")
            ->assertInertia(fn (Assert $page) => $page->where('can', ['update' => false, 'comment' => true]));
    }

    #[Test]
    public function show_hides_tasks_of_private_and_foreign_projects(): void
    {
        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $hidden = $this->taskIn($private);
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)->get("/tasks/{$hidden->id}")->assertNotFound();
        $this->actingAs(User::factory()->create())->get("/tasks/{$task->id}")->assertNotFound();
    }

    #[Test]
    public function edit_page_renders_for_members(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->get("/tasks/{$task->id}/edit")->assertForbidden();
        $this->actingAs(User::factory()->create())->get("/tasks/{$task->id}/edit")->assertNotFound();

        $this->actingAs($this->member)
            ->get("/tasks/{$task->id}/edit")
            ->assertInertia(fn (Assert $page) => $page
                ->component('Tasks/Edit')
                ->where('task.id', $task->id)
                ->has('task.reporter')
                ->where('project.id', $this->project->id)
                ->has('members', 1)
                ->has('labels', 0));
    }

    #[Test]
    public function members_can_update_a_task(): void
    {
        Event::fake();
        $other = $this->memberOf($this->organization);
        $task = $this->taskIn($this->project, [
            'title' => 'Old',
            'description' => null,
            'priority' => Priority::Low,
            'due_on' => '2026-12-01',
            'assignee_id' => $other->id,
        ]);
        $columnId = $task->column_id;

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}", [
                'title' => 'New',
                'description' => null,
                'priority' => 'urgent',
                'due_on' => '2026-12-24',
                'estimate_minutes' => null,
                'recurrence' => 'none',
                'column_id' => 999,
                'assignee_id' => null,
            ])
            ->assertRedirect("/tasks/{$task->id}")
            ->assertSessionHas('success');

        $task->refresh();
        $this->assertSame('New', $task->title);
        $this->assertSame(Priority::Urgent, $task->priority);
        $this->assertSame($columnId, $task->column_id);
        $this->assertSame($other->id, $task->assignee_id);

        Event::assertDispatched(TaskUpdated::class, fn (TaskUpdated $event) => $event->actor->is($this->member)
            && $event->changes === [
                'title' => ['Old', 'New'],
                'priority' => ['low', 'urgent'],
                'due_on' => ['2026-12-01', '2026-12-24'],
            ]);
    }

    #[Test]
    public function updating_without_changes_dispatches_nothing(): void
    {
        Event::fake();
        $task = $this->taskIn($this->project, ['title' => 'Same', 'description' => null, 'due_on' => '2026-12-24']);

        $this->actingAs($this->member)->put("/tasks/{$task->id}", [
            'title' => 'Same',
            'description' => null,
            'priority' => 'none',
            'due_on' => '2026-12-24',
            'estimate_minutes' => null,
            'recurrence' => 'none',
        ])->assertSessionHasNoErrors();

        Event::assertNotDispatched(TaskUpdated::class);
    }

    #[Test]
    public function update_validates_input_and_permissions(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->from("/tasks/{$task->id}/edit")
            ->put("/tasks/{$task->id}", ['title' => '', 'priority' => 'meh', 'due_on' => 'soon', 'estimate_minutes' => -1, 'recurrence' => 'hourly'])
            ->assertRedirect("/tasks/{$task->id}/edit")
            ->assertSessionHasErrors(['title', 'priority', 'due_on', 'estimate_minutes', 'recurrence']);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->put("/tasks/{$task->id}", ['title' => 'x'])->assertForbidden();
        $this->actingAs(User::factory()->create())->put("/tasks/{$task->id}", ['title' => 'x'])->assertNotFound();
    }

    #[Test]
    public function deleting_a_task_removes_subtasks_files_and_gaps(): void
    {
        Storage::fake('local');
        $todo = $this->project->columns->first();
        $doing = $this->project->columns()->firstWhere('name', 'In Progress');
        $first = $this->taskIn($this->project);
        $task = $this->taskIn($this->project);
        $last = $this->taskIn($this->project);
        $doingFirst = $this->taskIn($this->project, column: $doing);
        $subtask = $this->taskIn($this->project, ['parent_id' => $task->id], $doing);
        $doingLast = $this->taskIn($this->project, column: $doing);
        Storage::disk('local')->put('attachments/x/file.txt', 'hello');
        Attachment::factory()->for($subtask)->create(['path' => 'attachments/x/file.txt']);

        $this->actingAs($this->member)
            ->delete("/tasks/{$task->id}")
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHas('success');

        $this->assertModelMissing($task);
        $this->assertModelMissing($subtask);
        Storage::disk('local')->assertMissing('attachments/x/file.txt');
        $this->assertSame([$first->id, $last->id], $todo->orderedTaskIds());
        $this->assertSame([0, 1], [$first->fresh()->position, $last->fresh()->position]);
        $this->assertSame([0, 1], [$doingFirst->fresh()->position, $doingLast->fresh()->position]);
    }

    #[Test]
    public function delete_requires_write_access(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))->delete("/tasks/{$task->id}")->assertForbidden();
        $this->actingAs(User::factory()->create())->delete("/tasks/{$task->id}")->assertNotFound();

        $this->assertModelExists($task);
    }

    /**
     * @param  array<string, string>  $query
     * @param  list<Task>  $expected  in display order (number descending)
     */
    private function assertFiltered(array $query, array $expected): void
    {
        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/tasks?".http_build_query($query))
            ->assertInertia(fn (Assert $page) => $page
                ->where('tasks.total', count($expected))
                ->where('tasks.data', fn ($tasks) => collect($tasks)->pluck('id')->all() === array_map(fn (Task $task) => $task->id, $expected)));
    }
}
