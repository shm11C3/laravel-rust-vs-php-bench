<?php

namespace Tests\Feature\Listeners;

use App\Enums\ActivityKind;
use App\Events\AttachmentUploaded;
use App\Events\CommentPosted;
use App\Events\MemberJoined;
use App\Events\TaskAssigned;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Events\TaskReopened;
use App\Events\TaskUpdated;
use App\Listeners\RecordActivity;
use App\Models\Activity;
use App\Models\Attachment;
use App\Models\Comment;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class RecordActivityTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private Task $task;

    private User $actor;

    private RecordActivity $listener;

    protected function setUp(): void
    {
        parent::setUp();

        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization);
        $this->task = $this->taskIn($this->project);
        $this->actor = $this->memberOf($this->organization);
        $this->listener = new RecordActivity;
    }

    #[Test]
    public function task_events_are_logged_with_their_properties(): void
    {
        $this->listener->handleTaskCreated(new TaskCreated($this->task, $this->actor));
        $this->listener->handleTaskUpdated(new TaskUpdated($this->task, $this->actor, ['title' => ['Old', 'New'], 'labels' => [[1], [1, 2]]]));
        $this->listener->handleTaskMoved(new TaskMoved($this->task, $this->actor, 10, 11));
        $this->listener->handleTaskAssigned(new TaskAssigned($this->task, $this->actor, null, $this->actor->id));
        $this->listener->handleTaskCompleted(new TaskCompleted($this->task, $this->actor));
        $this->listener->handleTaskReopened(new TaskReopened($this->task, $this->actor));

        $activities = Activity::query()->orderBy('id')->get();

        $this->assertSame(
            ['task_created', 'task_updated', 'task_moved', 'task_assigned', 'task_completed', 'task_reopened'],
            $activities->map(fn (Activity $activity) => $activity->kind->value)->all(),
        );
        $this->assertEquals([
            [],
            ['changes' => ['title' => ['Old', 'New'], 'labels' => [[1], [1, 2]]]],
            ['from_column' => 10, 'to_column' => 11],
            ['from' => null, 'to' => $this->actor->id],
            [],
            [],
        ], $activities->pluck('properties')->all());

        foreach ($activities as $activity) {
            $this->assertSame($this->organization->id, $activity->organization_id);
            $this->assertSame($this->project->id, $activity->project_id);
            $this->assertSame($this->task->id, $activity->task_id);
            $this->assertSame($this->actor->id, $activity->user_id);
        }
    }

    #[Test]
    public function comments_and_attachments_are_logged_for_their_author(): void
    {
        $comment = Comment::factory()->for($this->task)->create();
        $attachment = Attachment::factory()->for($this->task)->create(['filename' => 'spec.pdf']);

        $this->listener->handleCommentPosted(new CommentPosted($comment, []));
        $this->listener->handleAttachmentUploaded(new AttachmentUploaded($attachment));

        $this->assertDatabaseHas('activities', [
            'task_id' => $this->task->id,
            'user_id' => $comment->user_id,
            'kind' => ActivityKind::CommentPosted,
        ]);
        $this->assertEquals(['comment_id' => $comment->id], Activity::query()->where('kind', ActivityKind::CommentPosted)->sole()->properties);
        $this->assertEquals(
            ['attachment_id' => $attachment->id, 'filename' => 'spec.pdf'],
            Activity::query()->where('kind', ActivityKind::AttachmentUploaded)->where('user_id', $attachment->user_id)->sole()->properties,
        );
    }

    #[Test]
    public function joining_is_logged_for_the_organization_only(): void
    {
        $membership = Membership::factory()->for($this->organization)->create();

        $this->listener->handleMemberJoined(new MemberJoined($membership));

        $activity = Activity::sole();
        $this->assertSame(ActivityKind::MemberJoined, $activity->kind);
        $this->assertSame($this->organization->id, $activity->organization_id);
        $this->assertSame($membership->user_id, $activity->user_id);
        $this->assertNull($activity->project_id);
        $this->assertNull($activity->task_id);
    }

    #[Test]
    public function the_listener_records_what_the_endpoints_do(): void
    {
        $this->actingAs($this->actor)->post("/projects/{$this->project->id}/tasks", ['title' => 'Write docs']);

        $task = Task::query()->where('title', 'Write docs')->sole();
        $this->assertDatabaseHas('activities', ['task_id' => $task->id, 'user_id' => $this->actor->id, 'kind' => ActivityKind::TaskCreated]);
    }
}
