<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Enums\Visibility;
use App\Events\TaskAssigned;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskAssignmentTest extends TestCase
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

        $this->put("/tasks/{$task->id}/assignment", ['assignee_id' => null])->assertRedirect('/login');
    }

    #[Test]
    public function members_can_assign_a_task(): void
    {
        $previous = $this->memberOf($this->organization);
        $assignee = $this->memberOf($this->organization, Role::Admin);
        $task = $this->taskIn($this->project, ['assignee_id' => $previous->id]);

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}/assignment", ['assignee_id' => $assignee->id])
            ->assertRedirect("/tasks/{$task->id}")
            ->assertSessionHas('success');

        $this->assertSame($assignee->id, $task->fresh()->assignee_id);
        Event::assertDispatched(TaskAssigned::class, fn (TaskAssigned $event) => $event->task->is($task)
            && $event->actor->is($this->member)
            && $event->fromUserId === $previous->id
            && $event->toUserId === $assignee->id);
    }

    #[Test]
    public function members_can_unassign_a_task(): void
    {
        $task = $this->taskIn($this->project, ['assignee_id' => $this->member->id]);

        $this->actingAs($this->member)->put("/tasks/{$task->id}/assignment", ['assignee_id' => null]);

        $this->assertNull($task->fresh()->assignee_id);
        Event::assertDispatched(TaskAssigned::class, fn (TaskAssigned $event) => $event->toUserId === null);
    }

    #[Test]
    public function reassigning_the_same_person_dispatches_nothing(): void
    {
        $task = $this->taskIn($this->project, ['assignee_id' => $this->member->id]);

        $this->actingAs($this->member)->put("/tasks/{$task->id}/assignment", ['assignee_id' => $this->member->id]);

        Event::assertNotDispatched(TaskAssigned::class);
    }

    #[Test]
    public function the_assignee_must_be_a_non_guest_who_can_see_the_project(): void
    {
        $task = $this->taskIn($this->project);
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        foreach ([$guest->id, $outsider->id, 'abc'] as $assigneeId) {
            $this->actingAs($this->member)
                ->from("/tasks/{$task->id}")
                ->put("/tasks/{$task->id}/assignment", ['assignee_id' => $assigneeId])
                ->assertRedirect("/tasks/{$task->id}")
                ->assertSessionHasErrors('assignee_id');
        }

        $private = $this->projectIn($this->organization, ['visibility' => Visibility::Private]);
        $private->members()->attach($this->member);
        $privateTask = $this->taskIn($private);
        $notJoined = $this->memberOf($this->organization);

        $this->actingAs($this->member)
            ->put("/tasks/{$privateTask->id}/assignment", ['assignee_id' => $notJoined->id])
            ->assertSessionHasErrors('assignee_id');

        Event::assertNotDispatched(TaskAssigned::class);
    }

    #[Test]
    public function assignment_requires_write_access(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->put("/tasks/{$task->id}/assignment", ['assignee_id' => $this->member->id])
            ->assertForbidden();
        $this->actingAs(User::factory()->create())
            ->put("/tasks/{$task->id}/assignment", ['assignee_id' => $this->member->id])
            ->assertNotFound();
    }
}
