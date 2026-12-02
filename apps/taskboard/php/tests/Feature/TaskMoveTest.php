<?php

namespace Tests\Feature;

use App\Enums\Recurrence;
use App\Enums\Role;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Events\TaskReopened;
use App\Models\Column;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskMoveTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    private Column $todo;

    private Column $doing;

    private Column $done;

    protected function setUp(): void
    {
        parent::setUp();

        Event::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization);
        [$this->todo, $this->doing, $this->done] = $this->project->columns->all();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $task = $this->taskIn($this->project);

        $this->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id])->assertRedirect('/login');
    }

    #[Test]
    public function moving_to_another_column_resequences_both(): void
    {
        [$a, $b, $c] = [$this->taskIn($this->project), $this->taskIn($this->project), $this->taskIn($this->project)];
        [$x, $y] = [$this->taskIn($this->project, column: $this->doing), $this->taskIn($this->project, column: $this->doing)];

        $this->actingAs($this->member)
            ->post("/tasks/{$b->id}/move", ['column_id' => $this->doing->id, 'position' => 1])
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHas('success');

        $this->assertBoard($this->todo, [$a, $c]);
        $this->assertBoard($this->doing, [$x, $b, $y]);
        Event::assertDispatched(TaskMoved::class, fn (TaskMoved $event) => $event->task->is($b)
            && $event->fromColumnId === $this->todo->id
            && $event->toColumnId === $this->doing->id
            && $event->actor->is($this->member));
    }

    #[Test]
    public function without_a_position_the_task_goes_last(): void
    {
        $task = $this->taskIn($this->project);
        $existing = $this->taskIn($this->project, column: $this->doing);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id, 'position' => null]);

        $this->assertBoard($this->doing, [$existing, $task]);
    }

    #[Test]
    public function moving_within_a_column_reorders_it(): void
    {
        [$a, $b, $c] = [$this->taskIn($this->project), $this->taskIn($this->project), $this->taskIn($this->project)];

        $this->actingAs($this->member)->post("/tasks/{$c->id}/move", ['column_id' => $this->todo->id, 'position' => 0]);

        $this->assertBoard($this->todo, [$c, $a, $b]);
        Event::assertNotDispatched(TaskMoved::class);
    }

    #[Test]
    public function an_out_of_range_position_goes_last(): void
    {
        [$a, $b] = [$this->taskIn($this->project), $this->taskIn($this->project)];

        $this->actingAs($this->member)->post("/tasks/{$a->id}/move", ['column_id' => $this->todo->id, 'position' => 99]);

        $this->assertBoard($this->todo, [$b, $a]);
    }

    #[Test]
    public function the_wip_limit_blocks_moves_into_a_full_column(): void
    {
        $this->doing->update(['wip_limit' => 1]);
        $this->taskIn($this->project, column: $this->doing);
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}")
            ->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id])
            ->assertRedirect("/projects/{$this->project->id}")
            ->assertSessionHasErrors('column_id');

        $this->assertSame($this->todo->id, $task->fresh()->column_id);
        Event::assertNotDispatched(TaskMoved::class);
    }

    #[Test]
    public function completed_tasks_do_not_count_toward_the_wip_limit_and_reordering_is_allowed(): void
    {
        $this->doing->update(['wip_limit' => 1]);
        $open = $this->taskIn($this->project, column: $this->doing);
        $finished = $this->taskIn($this->project, ['completed_at' => now()], $this->doing);
        $task = $this->taskIn($this->project);

        $this->actingAs($this->member)
            ->post("/tasks/{$open->id}/move", ['column_id' => $this->doing->id, 'position' => 1])
            ->assertSessionHasNoErrors();

        $this->doing->update(['wip_limit' => 2]);
        $this->actingAs($this->member)
            ->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id])
            ->assertSessionHasNoErrors();

        $this->assertBoard($this->doing, [$finished, $open, $task]);
    }

    #[Test]
    public function moving_into_a_done_column_completes_the_task(): void
    {
        $task = $this->taskIn($this->project, ['recurrence' => Recurrence::Daily, 'due_on' => '2026-12-02']);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/move", ['column_id' => $this->done->id]);

        $task->refresh();
        $this->assertNotNull($task->completed_at);
        $this->assertSame($this->done->id, $task->column_id);
        $this->assertSame('2026-12-03', Task::where('number', '!=', $task->number)->sole()->due_on->toDateString());
        Event::assertDispatched(TaskMoved::class);
        Event::assertDispatched(TaskCompleted::class, fn (TaskCompleted $event) => $event->task->is($task));
        Event::assertDispatched(TaskCreated::class);
    }

    #[Test]
    public function moving_out_of_a_done_column_reopens_the_task(): void
    {
        $task = $this->taskIn($this->project, ['completed_at' => now()], $this->done);

        $this->actingAs($this->member)->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id]);

        $task->refresh();
        $this->assertNull($task->completed_at);
        $this->assertSame($this->doing->id, $task->column_id);
        Event::assertDispatched(TaskReopened::class);
        Event::assertNotDispatched(TaskCompleted::class);
    }

    #[Test]
    public function move_validates_input(): void
    {
        $task = $this->taskIn($this->project);
        $foreign = $this->projectIn($this->organization)->columns->first();

        $this->actingAs($this->member)
            ->from("/projects/{$this->project->id}")
            ->post("/tasks/{$task->id}/move", ['column_id' => $foreign->id, 'position' => -1])
            ->assertSessionHasErrors(['column_id', 'position']);

        $this->actingAs($this->member)
            ->post("/tasks/{$task->id}/move", [])
            ->assertSessionHasErrors('column_id');
    }

    #[Test]
    public function move_requires_write_access(): void
    {
        $task = $this->taskIn($this->project);
        $archived = $this->projectIn($this->organization, ['archived_at' => now()]);
        $archivedTask = $this->taskIn($archived);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id])
            ->assertForbidden();
        $this->actingAs(User::factory()->create())
            ->post("/tasks/{$task->id}/move", ['column_id' => $this->doing->id])
            ->assertNotFound();
        $this->actingAs($this->member)
            ->post("/tasks/{$archivedTask->id}/move", ['column_id' => $archived->columns->last()->id])
            ->assertForbidden();
    }

    /**
     * @param  list<Task>  $tasks
     */
    private function assertBoard(Column $column, array $tasks): void
    {
        $this->assertSame(
            array_map(fn (Task $task) => [$task->id, $column->id], $tasks),
            $column->tasks()->get()->map(fn (Task $task) => [$task->id, $task->column_id])->all(),
        );
        $this->assertSame(range(0, count($tasks) - 1), $column->tasks()->pluck('position')->all());
    }
}
