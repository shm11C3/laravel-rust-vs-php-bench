<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Events\TaskUpdated;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskLabelTest extends TestCase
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

        $this->put("/tasks/{$task->id}/labels", ['label_ids' => []])->assertRedirect('/login');
    }

    #[Test]
    public function members_can_replace_a_tasks_labels(): void
    {
        [$bug, $chore, $docs] = Label::factory()->for($this->project)->count(3)->create();
        $task = $this->taskIn($this->project);
        $task->labels()->attach([$bug->id, $chore->id]);

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}/labels", ['label_ids' => [$docs->id, $chore->id]])
            ->assertRedirect("/tasks/{$task->id}")
            ->assertSessionHas('success');

        $this->assertEqualsCanonicalizing([$chore->id, $docs->id], $task->labels()->pluck('labels.id')->all());
        Event::assertDispatched(TaskUpdated::class, fn (TaskUpdated $event) => $event->actor->is($this->member)
            && $event->changes === ['labels' => [[$bug->id, $chore->id], [$chore->id, $docs->id]]]);
    }

    #[Test]
    public function an_empty_list_removes_all_labels(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $task = $this->taskIn($this->project);
        $task->labels()->attach($label);

        $this->actingAs($this->member)
            ->put("/tasks/{$task->id}/labels", ['label_ids' => []])
            ->assertSessionHasNoErrors();

        $this->assertSame(0, $task->labels()->count());
        Event::assertDispatched(TaskUpdated::class, fn (TaskUpdated $event) => $event->changes === ['labels' => [[$label->id], []]]);
    }

    #[Test]
    public function unchanged_labels_dispatch_nothing(): void
    {
        $label = Label::factory()->for($this->project)->create();
        $task = $this->taskIn($this->project);
        $task->labels()->attach($label);

        $this->actingAs($this->member)->put("/tasks/{$task->id}/labels", ['label_ids' => [$label->id]]);

        Event::assertNotDispatched(TaskUpdated::class);
    }

    #[Test]
    public function only_labels_of_the_same_project_are_accepted(): void
    {
        $own = Label::factory()->for($this->project)->create();
        $foreign = Label::factory()->create();
        $task = $this->taskIn($this->project);

        foreach ([[$own->id, $foreign->id], ['x'], 'nope', null] as $labelIds) {
            $this->actingAs($this->member)
                ->from("/tasks/{$task->id}")
                ->put("/tasks/{$task->id}/labels", ['label_ids' => $labelIds])
                ->assertRedirect("/tasks/{$task->id}")
                ->assertSessionHasErrors('label_ids');
        }

        $this->assertSame(0, $task->labels()->count());
    }

    #[Test]
    public function labels_require_write_access(): void
    {
        $task = $this->taskIn($this->project);

        $this->actingAs($this->memberOf($this->organization, Role::Guest))
            ->put("/tasks/{$task->id}/labels", ['label_ids' => []])
            ->assertForbidden();
        $this->actingAs(User::factory()->create())
            ->put("/tasks/{$task->id}/labels", ['label_ids' => []])
            ->assertNotFound();
    }
}
