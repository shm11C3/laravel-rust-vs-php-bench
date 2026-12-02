<?php

namespace Tests\Feature;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Task;
use App\Models\User;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskWatcherTest extends TestCase
{
    private Organization $organization;

    private Task $task;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->task = $this->taskIn($this->projectIn($this->organization));
    }

    #[Test]
    public function guests_are_redirected_to_login(): void
    {
        $this->post("/tasks/{$this->task->id}/watcher")->assertRedirect('/login');
        $this->delete("/tasks/{$this->task->id}/watcher")->assertRedirect('/login');
    }

    #[Test]
    public function anyone_who_can_see_the_project_can_watch_once(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest);

        $this->actingAs($guest)
            ->post("/tasks/{$this->task->id}/watcher")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');
        $this->actingAs($guest)->post("/tasks/{$this->task->id}/watcher");

        $this->assertSame([$guest->id], $this->task->watchers()->pluck('users.id')->all());
    }

    #[Test]
    public function watchers_can_stop_watching(): void
    {
        $member = $this->memberOf($this->organization);
        $other = $this->memberOf($this->organization);
        $this->task->watchers()->attach([$member->id, $other->id]);

        $this->actingAs($member)
            ->delete("/tasks/{$this->task->id}/watcher")
            ->assertRedirect("/tasks/{$this->task->id}")
            ->assertSessionHas('success');

        $this->assertSame([$other->id], $this->task->watchers()->pluck('users.id')->all());
    }

    #[Test]
    public function outsiders_and_archived_projects_cannot_be_watched(): void
    {
        $this->actingAs(User::factory()->create())->post("/tasks/{$this->task->id}/watcher")->assertNotFound();
        $this->actingAs(User::factory()->create())->delete("/tasks/{$this->task->id}/watcher")->assertNotFound();

        $archivedTask = $this->taskIn($this->projectIn($this->organization, ['archived_at' => now()]));
        $this->actingAs($this->memberOf($this->organization))->post("/tasks/{$archivedTask->id}/watcher")->assertForbidden();

        $this->assertSame(0, $this->task->watchers()->count());
    }
}
