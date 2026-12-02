<?php

namespace Tests\Feature;

use App\Enums\AutomationTrigger;
use App\Enums\Role;
use App\Enums\Visibility;
use App\Models\AutomationRule;
use App\Models\Column;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\TaskDependency;
use App\Models\User;
use App\Services\TaskBoard;
use Illuminate\Support\Facades\Mail;
use Inertia\Testing\AssertableInertia as Assert;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskDependencyTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    private Task $task;

    private Task $blocker;

    private Column $done;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->member = $this->memberOf($this->organization);
        $this->task = $this->taskIn($this->project, ['title' => 'Release']);
        $this->blocker = $this->taskIn($this->project, ['title' => 'Write tests']);
        $this->done = $this->project->columns()->where('is_done', true)->firstOrFail();
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $dependency = $this->dependOn($this->blocker);

        $this->post("/tasks/{$this->task->id}/dependencies", ['blocked_by_id' => $this->blocker->id])->assertRedirect('/login');
        $this->delete("/task-dependencies/{$dependency->id}")->assertRedirect('/login');
    }

    #[Test]
    public function members_can_add_a_blocker(): void
    {
        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/dependencies", ['blocked_by_id' => $this->blocker->id])
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $this->assertDatabaseHas('task_dependencies', ['task_id' => $this->task->id, 'blocked_by_id' => $this->blocker->id]);
    }

    #[Test]
    public function the_blocker_must_be_another_task_of_the_project_without_a_cycle(): void
    {
        $foreign = Task::factory()->create();
        $third = $this->taskIn($this->project);
        $this->dependOn($this->blocker);
        TaskDependency::factory()->create(['task_id' => $this->blocker->id, 'blocked_by_id' => $third->id]);

        $invalid = [
            'missing' => null,
            'not a number' => 'abc',
            'unknown' => 999999,
            'another project' => $foreign->id,
            'itself' => $this->task->id,
            'already blocking' => $this->blocker->id,
        ];

        foreach ($invalid as $case => $blockedById) {
            $this->actingAs($this->member)
                ->from("/tasks/{$this->task->id}")
                ->post("/tasks/{$this->task->id}/dependencies", ['blocked_by_id' => $blockedById])
                ->assertRedirect("/tasks/{$this->task->id}")
                ->assertSessionHasErrors('blocked_by_id', "Expected a blocked_by_id error for: {$case}");
        }

        $this->actingAs($this->member)
            ->post("/tasks/{$third->id}/dependencies", ['blocked_by_id' => $this->task->id])
            ->assertSessionHasErrors('blocked_by_id');

        $this->assertSame(2, TaskDependency::count());
    }

    #[Test]
    public function writing_dependencies_needs_member_access(): void
    {
        $dependency = $this->dependOn($this->blocker);
        $other = $this->taskIn($this->project);
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        $this->actingAs($guest)->post("/tasks/{$this->task->id}/dependencies", ['blocked_by_id' => $other->id])->assertForbidden();
        $this->actingAs($guest)->delete("/task-dependencies/{$dependency->id}")->assertForbidden();
        $this->actingAs($outsider)->post("/tasks/{$this->task->id}/dependencies", ['blocked_by_id' => $other->id])->assertNotFound();
        $this->actingAs($outsider)->delete("/task-dependencies/{$dependency->id}")->assertNotFound();

        $this->project->update(['archived_at' => now()]);
        $this->actingAs($this->member)->post("/tasks/{$this->task->id}/dependencies", ['blocked_by_id' => $other->id])->assertForbidden();

        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $hidden = $this->taskIn($private);
        $this->actingAs($this->member)->post("/tasks/{$hidden->id}/dependencies", ['blocked_by_id' => $hidden->id])->assertNotFound();

        $this->assertModelExists($dependency);
        $this->assertSame(1, TaskDependency::count());
    }

    #[Test]
    public function members_can_remove_a_dependency(): void
    {
        $dependency = $this->dependOn($this->blocker);

        $this->actingAs($this->member)
            ->delete("/task-dependencies/{$dependency->id}")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $this->assertModelMissing($dependency);
    }

    #[Test]
    public function the_task_page_lists_both_directions(): void
    {
        $blocked = $this->dependOn($this->blocker);
        $waiting = $this->taskIn($this->project, ['title' => 'Announce']);
        $blocking = TaskDependency::factory()->create(['task_id' => $waiting->id, 'blocked_by_id' => $this->task->id]);

        $this->actingAs($this->member)
            ->get("/tasks/{$this->task->id}")
            ->assertInertia(fn (Assert $page) => $page
                ->where('blocked_by', [[
                    'id' => $blocked->id,
                    'task' => ['id' => $this->blocker->id, 'key' => "WEB-{$this->blocker->number}", 'title' => 'Write tests', 'completed_at' => null],
                ]])
                ->where('blocking', [[
                    'id' => $blocking->id,
                    'task' => ['id' => $waiting->id, 'key' => "WEB-{$waiting->number}", 'title' => 'Announce', 'completed_at' => null],
                ]]));
    }

    #[Test]
    public function open_blockers_prevent_completion(): void
    {
        $this->dependOn($this->blocker);

        $this->actingAs($this->member)
            ->from("/tasks/{$this->task->id}")
            ->post("/tasks/{$this->task->id}/completion")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHasErrors('task');

        $this->assertNull($this->task->fresh()->completed_at);

        $this->blocker->update(['completed_at' => now()]);

        $this->actingAs($this->member)->post("/tasks/{$this->task->id}/completion")->assertSessionHasNoErrors();
        $this->assertNotNull($this->task->fresh()->completed_at);
    }

    #[Test]
    public function open_blockers_prevent_moving_into_a_done_column(): void
    {
        $this->dependOn($this->blocker);
        $doing = $this->project->columns()->where('name', 'In Progress')->firstOrFail();

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/move", ['column_id' => $this->done->id])
            ->assertSessionHasErrors('column_id');

        $this->assertNotSame($this->done->id, $this->task->fresh()->column_id);

        $this->actingAs($this->member)
            ->post("/tasks/{$this->task->id}/move", ['column_id' => $doing->id])
            ->assertSessionHasNoErrors();
    }

    #[Test]
    public function automation_skips_moves_that_would_complete_a_blocked_task(): void
    {
        $doing = $this->project->columns()->where('name', 'In Progress')->firstOrFail();
        AutomationRule::factory()->for($this->project)->create([
            'trigger' => AutomationTrigger::TaskMoved,
            'conditions' => [['field' => 'column', 'operator' => 'is', 'value' => $doing->id]],
            'actions' => [['type' => 'move_to_column', 'value' => $this->done->id]],
        ]);
        $this->dependOn($this->blocker);
        $free = $this->taskIn($this->project);
        $board = app(TaskBoard::class);

        $board->move($this->task, $doing, null, $this->member);
        $board->move($free, $doing, null, $this->member);

        $this->assertSame($doing->id, $this->task->fresh()->column_id);
        $this->assertNull($this->task->fresh()->completed_at);
        $this->assertSame($this->done->id, $free->fresh()->column_id);
        $this->assertNotNull($free->fresh()->completed_at);
    }

    private function dependOn(Task $blocker): TaskDependency
    {
        return TaskDependency::factory()->create(['task_id' => $this->task->id, 'blocked_by_id' => $blocker->id]);
    }
}
