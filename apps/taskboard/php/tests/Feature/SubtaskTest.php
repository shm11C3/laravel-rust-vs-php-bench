<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Events\TaskCreated;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class SubtaskTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    protected function setUp(): void
    {
        parent::setUp();

        Event::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization);
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $task = $this->taskIn($this->project);

        $this->post("/tasks/{$task->id}/subtasks", ['title' => 'Step'])->assertRedirect('/login');
    }

    #[Test]
    public function subtasks_are_created_in_the_parents_column(): void
    {
        $doing = $this->project->columns()->firstWhere('name', 'In Progress');
        $doing->update(['wip_limit' => 1]);
        $parent = $this->taskIn($this->project, column: $doing);

        $this->actingAs($this->member)
            ->post("/tasks/{$parent->id}/subtasks", ['title' => 'Step one'])
            ->assertRedirect("/tasks/{$parent->id}")
            ->assertSessionHas('success');

        $subtask = Task::firstWhere('title', 'Step one');
        $this->assertSame($parent->id, $subtask->parent_id);
        $this->assertSame($doing->id, $subtask->column_id);
        $this->assertSame(1, $subtask->position);
        $this->assertSame($parent->number + 1, $subtask->number);
        $this->assertSame($this->member->id, $subtask->reporter_id);
        Event::assertDispatched(TaskCreated::class, fn (TaskCreated $event) => $event->task->is($subtask));
    }

    #[Test]
    public function subtasks_cannot_be_nested(): void
    {
        $parent = $this->taskIn($this->project);
        $subtask = $this->taskIn($this->project, ['parent_id' => $parent->id]);

        $this->actingAs($this->member)
            ->from("/tasks/{$subtask->id}")
            ->post("/tasks/{$subtask->id}/subtasks", ['title' => 'Too deep'])
            ->assertRedirect("/tasks/{$subtask->id}")
            ->assertSessionHasErrors('parent');

        $this->assertSame(2, Task::count());
    }

    #[Test]
    public function the_title_is_validated(): void
    {
        $parent = $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->from("/tasks/{$parent->id}")
            ->post("/tasks/{$parent->id}/subtasks", ['title' => str_repeat('a', 201)])
            ->assertSessionHasErrors('title');
    }

    #[Test]
    public function subtasks_require_write_access(): void
    {
        $parent = $this->taskIn($this->project);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->post("/tasks/{$parent->id}/subtasks", ['title' => 'Step'])
            ->assertForbidden();
        $this->actingAs(User::factory()->create())
            ->post("/tasks/{$parent->id}/subtasks", ['title' => 'Step'])
            ->assertNotFound();
    }
}
