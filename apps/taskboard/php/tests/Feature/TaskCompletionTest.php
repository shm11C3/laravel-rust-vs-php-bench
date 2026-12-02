<?php

namespace Tests\Feature;

use App\Enums\Priority;
use App\Enums\Recurrence;
use App\Enums\Role;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Events\TaskReopened;
use App\Models\Column;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskCompletionTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    private Column $todo;

    private Column $done;

    protected function setUp(): void
    {
        parent::setUp();

        Event::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization);
        $this->todo = $this->project->columns->first();
        $this->done = $this->project->columns->last();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $task = $this->taskIn($this->project);

        $this->post("/tasks/{$task->id}/completion")->assertRedirect('/login');
        $this->delete("/tasks/{$task->id}/completion")->assertRedirect('/login');
    }

    #[Test]
    public function completing_moves_the_task_to_the_end_of_the_done_column(): void
    {
        $finished = $this->taskIn($this->project, ['completed_at' => now()], $this->done);
        $task = $this->taskIn($this->project);
        $sibling = $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->post("/tasks/{$task->id}/completion")
            ->assertRedirect("/tasks/{$task->id}")
            ->assertSessionHas('success');

        $task->refresh();
        $this->assertNotNull($task->completed_at);
        $this->assertSame($this->done->id, $task->column_id);
        $this->assertSame(1, $task->position);
        $this->assertSame(0, $finished->fresh()->position);
        $this->assertSame(0, $sibling->fresh()->position);
        Event::assertDispatched(TaskCompleted::class, fn (TaskCompleted $event) => $event->task->is($task) && $event->actor->is($this->member));
        Event::assertNotDispatched(TaskMoved::class);
        Event::assertNotDispatched(TaskCreated::class);
    }

    #[Test]
    public function completing_a_completed_task_does_nothing(): void
    {
        $completedAt = Carbon::parse('2026-01-01 09:00:00');
        $task = $this->taskIn($this->project, ['completed_at' => $completedAt]);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/completion")->assertRedirect("/tasks/{$task->id}");

        $this->assertTrue($task->fresh()->completed_at->equalTo($completedAt));
        $this->assertSame($this->todo->id, $task->fresh()->column_id);
        Event::assertNotDispatched(TaskCompleted::class);
    }

    #[Test]
    public function without_a_done_column_the_task_stays_put(): void
    {
        $this->done->update(['is_done' => false]);
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/completion");

        $this->assertNotNull($task->fresh()->completed_at);
        $this->assertSame($this->todo->id, $task->fresh()->column_id);
    }

    #[Test]
    public function completing_a_recurring_task_creates_the_next_one(): void
    {
        $assignee = $this->memberOf($this->organization);
        $label = Label::factory()->for($this->project)->create();
        $task = $this->taskIn($this->project, [
            'title' => 'Pay rent',
            'description' => 'Bank transfer',
            'priority' => Priority::High,
            'assignee_id' => $assignee->id,
            'recurrence' => Recurrence::Monthly,
            'estimate_minutes' => 15,
            'due_on' => '2026-04-30',
            'parent_id' => null,
        ], $this->project->columns()->firstWhere('name', 'In Progress'));
        $task->labels()->attach($label);
        $this->taskIn($this->project);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/completion");

        $next = Task::query()->where('title', 'Pay rent')->whereNull('completed_at')->sole();
        $this->assertNotSame($task->id, $next->id);
        $this->assertSame($task->number + 2, $next->number);
        $this->assertSame('2026-05-31', $next->due_on->toDateString());
        $this->assertSame('Bank transfer', $next->description);
        $this->assertSame(Priority::High, $next->priority);
        $this->assertSame($assignee->id, $next->assignee_id);
        $this->assertSame(Recurrence::Monthly, $next->recurrence);
        $this->assertSame(15, $next->estimate_minutes);
        $this->assertSame([$label->id], $next->labels->modelKeys());
        $this->assertSame($this->todo->id, $next->column_id);
        $this->assertSame(1, $next->position);
        Event::assertDispatched(TaskCreated::class, fn (TaskCreated $event) => $event->task->is($next));
    }

    #[Test]
    public function recurring_tasks_without_a_due_date_count_from_today_in_the_users_timezone(): void
    {
        Carbon::setTestNow('2026-12-02 22:00:00');
        $this->member->update(['timezone' => 'Asia/Tokyo']);
        $task = $this->taskIn($this->project, ['recurrence' => Recurrence::Weekly, 'due_on' => null]);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/completion");

        $next = Task::query()->whereKeyNot($task->id)->sole();
        $this->assertSame('2026-12-10', $next->due_on->toDateString());
    }

    #[Test]
    public function reopening_moves_the_task_out_of_the_done_column(): void
    {
        $existing = $this->taskIn($this->project);
        $task = $this->taskIn($this->project, ['completed_at' => now()], $this->done);

        $this->actingAs($this->member)
            ->delete("/tasks/{$task->id}/completion")
            ->assertRedirect("/tasks/{$task->id}")
            ->assertSessionHas('success');

        $task->refresh();
        $this->assertNull($task->completed_at);
        $this->assertSame($this->todo->id, $task->column_id);
        $this->assertSame(1, $task->position);
        $this->assertSame(0, $existing->fresh()->position);
        Event::assertDispatched(TaskReopened::class, fn (TaskReopened $event) => $event->task->is($task));
    }

    #[Test]
    public function reopening_an_open_task_does_nothing(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)->delete("/tasks/{$task->id}/completion")->assertRedirect("/tasks/{$task->id}");

        Event::assertNotDispatched(TaskReopened::class);
    }

    #[Test]
    public function completion_requires_write_access(): void
    {
        $task = $this->taskIn($this->project);
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        $this->actingAs($guest)->post("/tasks/{$task->id}/completion")->assertForbidden();
        $this->actingAs($guest)->delete("/tasks/{$task->id}/completion")->assertForbidden();
        $this->actingAs($outsider)->post("/tasks/{$task->id}/completion")->assertNotFound();
        $this->actingAs($outsider)->delete("/tasks/{$task->id}/completion")->assertNotFound();

        $this->assertNull($task->fresh()->completed_at);
    }
}
