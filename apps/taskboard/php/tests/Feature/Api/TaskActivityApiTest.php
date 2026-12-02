<?php

namespace Tests\Feature\Api;

use App\Enums\Role;
use App\Events\CommentPosted;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\TimeEntry;
use App\Models\User;
use Illuminate\Support\Facades\Event;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class TaskActivityApiTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $member;

    private Task $task;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->member = $this->memberOf($this->organization);
        $this->task = $this->taskIn($this->project);
    }

    #[Test]
    public function unauthenticated_requests_are_rejected(): void
    {
        $this->postJson("/api/v1/tasks/{$this->task->id}/comments", ['body' => 'Hi'])->assertUnauthorized();
        $this->getJson("/api/v1/tasks/{$this->task->id}/time-entries")->assertUnauthorized();
        $this->postJson("/api/v1/tasks/{$this->task->id}/time-entries", ['spent_on' => '2026-12-01', 'minutes' => 30])->assertUnauthorized();
    }

    #[Test]
    public function comments_are_posted_like_on_the_web(): void
    {
        Event::fake([CommentPosted::class]);
        $guest = $this->memberOf($this->organization, Role::Guest);

        $this->withApiToken($guest)
            ->postJson("/api/v1/tasks/{$this->task->id}/comments", ['body' => 'Looks good'])
            ->assertCreated()
            ->assertJsonPath('data.body', 'Looks good')
            ->assertJsonPath('data.user', $guest->toRef())
            ->assertJsonStructure(['data' => ['id', 'body', 'user', 'created_at']]);

        $comment = Comment::sole();
        $this->assertSame($guest->id, $comment->user_id);
        $this->assertTrue($this->task->watchers()->whereKey($guest->id)->exists());
        Event::assertDispatched(CommentPosted::class);
    }

    #[Test]
    public function comments_are_validated(): void
    {
        $this->withApiToken($this->member)
            ->postJson("/api/v1/tasks/{$this->task->id}/comments", ['body' => str_repeat('a', 10001)])
            ->assertUnprocessable()
            ->assertJsonValidationErrors('body');
    }

    #[Test]
    public function time_entries_are_listed_with_their_total(): void
    {
        $older = TimeEntry::factory()->for($this->task)->for($this->member)->create(['spent_on' => '2026-11-30', 'minutes' => 30]);
        $newer = TimeEntry::factory()->for($this->task)->create(['spent_on' => '2026-12-01', 'minutes' => 45, 'note' => 'Review']);
        TimeEntry::factory()->create();

        $this->withApiToken($this->member, ['read'])
            ->getJson("/api/v1/tasks/{$this->task->id}/time-entries")
            ->assertOk()
            ->assertJsonPath('total_minutes', 75)
            ->assertJsonCount(2, 'data')
            ->assertJsonPath('data.0.id', $newer->id)
            ->assertJsonPath('data.0.spent_on', '2026-12-01')
            ->assertJsonPath('data.0.note', 'Review')
            ->assertJsonPath('data.1.id', $older->id)
            ->assertJsonPath('data.1.user', $this->member->toRef());
    }

    #[Test]
    public function time_entries_are_logged_like_on_the_web(): void
    {
        $this->withApiToken($this->member)
            ->postJson("/api/v1/tasks/{$this->task->id}/time-entries", ['spent_on' => '2026-12-01', 'minutes' => 90, 'note' => null])
            ->assertCreated()
            ->assertJsonPath('data.minutes', 90)
            ->assertJsonPath('data.spent_on', '2026-12-01')
            ->assertJsonPath('data.user', $this->member->toRef());

        $this->assertDatabaseHas('time_entries', ['task_id' => $this->task->id, 'user_id' => $this->member->id, 'minutes' => 90]);

        $this->postJson("/api/v1/tasks/{$this->task->id}/time-entries", ['spent_on' => 'yesterday-ish', 'minutes' => 1441])
            ->assertUnprocessable()
            ->assertJsonValidationErrors(['spent_on', 'minutes']);
    }

    #[Test]
    public function permissions_follow_the_web_rules(): void
    {
        $guest = $this->memberOf($this->organization, Role::Guest);
        $outsider = User::factory()->create();

        $this->withApiToken($guest)
            ->postJson("/api/v1/tasks/{$this->task->id}/time-entries", ['spent_on' => '2026-12-01', 'minutes' => 30])
            ->assertForbidden();

        $this->withApiToken($outsider);
        $this->getJson("/api/v1/tasks/{$this->task->id}/time-entries")->assertNotFound();
        $this->postJson("/api/v1/tasks/{$this->task->id}/comments", ['body' => 'Hi'])->assertNotFound();

        $this->assertSame(0, TimeEntry::count());
        $this->assertSame(0, Comment::count());
    }
}
