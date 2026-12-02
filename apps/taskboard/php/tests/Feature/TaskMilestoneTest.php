<?php

namespace Tests\Feature;

use App\Events\TaskUpdated;
use App\Models\Milestone;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskMilestoneTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    private Milestone $milestone;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization);
        $this->milestone = Milestone::factory()->for($this->project)->create(['name' => 'Beta', 'due_on' => '2026-12-20']);
    }

    #[Test]
    public function tasks_can_be_created_in_a_milestone(): void
    {
        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/tasks", ['title' => 'Ship it', 'milestone_id' => $this->milestone->id])
            ->assertSessionHasNoErrors();

        $this->assertSame($this->milestone->id, Task::sole()->milestone_id);
    }

    #[Test]
    public function the_milestone_must_belong_to_the_project(): void
    {
        $foreign = Milestone::factory()->create();
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/tasks", ['title' => 'Ship it', 'milestone_id' => $foreign->id])
            ->assertSessionHasErrors('milestone_id');

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}", ['title' => 'Ship it', 'milestone_id' => $foreign->id])
            ->assertSessionHasErrors('milestone_id');

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}", ['title' => 'Ship it', 'milestone_id' => 'soon'])
            ->assertSessionHasErrors('milestone_id');
    }

    #[Test]
    public function closed_milestones_are_accepted(): void
    {
        $this->milestone->update(['closed_at' => now()]);

        $this->actingAs($this->member)
            ->post("/projects/{$this->project->id}/tasks", ['title' => 'Late work', 'milestone_id' => $this->milestone->id])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function updating_changes_the_milestone_and_records_it(): void
    {
        Event::fake([TaskUpdated::class]);
        $task = $this->taskIn($this->project, ['title' => 'Ship it']);

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}", ['title' => 'Ship it', 'milestone_id' => $this->milestone->id])
            ->assertRedirect("/tasks/{$task->id}");

        $this->assertSame($this->milestone->id, $task->fresh()->milestone_id);
        Event::assertDispatched(TaskUpdated::class, fn (TaskUpdated $event) => $event->changes['milestone_id'] === [null, $this->milestone->id]);

        $this->actingAs($this->member)->put("/tasks/{$task->id}", ['title' => 'Ship it, again']);
        $this->assertSame($this->milestone->id, $task->fresh()->milestone_id);

        $this->actingAs($this->member)->put("/tasks/{$task->id}", ['title' => 'Ship it', 'milestone_id' => null]);
        $this->assertNull($task->fresh()->milestone_id);
    }

    #[Test]
    public function task_pages_offer_the_open_milestones(): void
    {
        $sooner = Milestone::factory()->for($this->project)->create(['name' => 'Alpha', 'due_on' => '2026-12-10']);
        Milestone::factory()->for($this->project)->closed()->create();
        Milestone::factory()->create();
        $task = $this->taskIn($this->project, ['milestone_id' => $this->milestone->id]);
        $expected = [['id' => $sooner->id, 'name' => 'Alpha'], ['id' => $this->milestone->id, 'name' => 'Beta']];

        $this->actingAs($this->member)
            ->get("/projects/{$this->project->id}/tasks/create")
            ->assertInertia(fn (Assert $page) => $page->where('milestones', $expected));

        $this->actingAs($this->member)
            ->get("/tasks/{$task->id}/edit")
            ->assertInertia(fn (Assert $page) => $page->where('milestones', $expected)->where('task.milestone_id', $this->milestone->id));

        $this->actingAs($this->member)
            ->get("/tasks/{$task->id}")
            ->assertInertia(fn (Assert $page) => $page->where('milestones', $expected)->where('task.milestone_id', $this->milestone->id));
    }
}
