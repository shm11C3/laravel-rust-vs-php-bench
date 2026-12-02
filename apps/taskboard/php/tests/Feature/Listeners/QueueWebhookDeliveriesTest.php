<?php

namespace Tests\Feature\Listeners;

use App\Events\AttachmentUploaded;
use App\Events\CommentPosted;
use App\Events\MemberJoined;
use App\Events\TaskAssigned;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Events\TaskUpdated;
use App\Jobs\DeliverWebhook;
use App\Listeners\QueueWebhookDeliveries;
use App\Models\Attachment;
use App\Models\Comment;
use App\Models\Membership;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Models\Webhook;
use Illuminate\Support\Facades\Queue;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class QueueWebhookDeliveriesTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private Task $task;

    private User $actor;

    private QueueWebhookDeliveries $listener;

    protected function setUp(): void
    {
        parent::setUp();

        Queue::fake();
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->task = $this->taskIn($this->project, ['title' => 'Fix login']);
        $this->actor = $this->memberOf($this->organization);
        $this->listener = new QueueWebhookDeliveries;
    }

    #[Test]
    public function deliveries_go_to_enabled_subscribed_webhooks_of_the_organization(): void
    {
        $subscribed = Webhook::factory()->for($this->organization)->create(['events' => ['task.moved', 'task.created']]);
        Webhook::factory()->for($this->organization)->create(['events' => ['task.created'], 'enabled' => false]);
        Webhook::factory()->for($this->organization)->create(['events' => ['comment.posted']]);
        Webhook::factory()->create(['events' => ['task.created']]);

        $this->listener->handleTaskCreated(new TaskCreated($this->task, $this->actor));

        Queue::assertPushed(DeliverWebhook::class, 1);
        Queue::assertPushed(DeliverWebhook::class, fn (DeliverWebhook $job) => $job->webhook->is($subscribed)
            && $job->payload['event'] === 'task.created'
            && is_string($job->payload['occurred_at'])
            && $job->payload['data']['id'] === $this->task->id
            && $job->payload['data']['key'] === "WEB-{$this->task->number}"
            && $job->payload['data']['title'] === 'Fix login');
    }

    #[Test]
    public function every_task_event_has_its_own_name(): void
    {
        Webhook::factory()->for($this->organization)->create([
            'events' => ['task.created', 'task.updated', 'task.moved', 'task.assigned', 'task.completed'],
        ]);

        $this->listener->handleTaskCreated(new TaskCreated($this->task, $this->actor));
        $this->listener->handleTaskUpdated(new TaskUpdated($this->task, $this->actor, ['title' => ['A', 'B']]));
        $this->listener->handleTaskMoved(new TaskMoved($this->task, $this->actor, 1, 2));
        $this->listener->handleTaskAssigned(new TaskAssigned($this->task, $this->actor, null, $this->actor->id));
        $this->listener->handleTaskCompleted(new TaskCompleted($this->task, $this->actor));

        $this->assertSame(
            ['task.created', 'task.updated', 'task.moved', 'task.assigned', 'task.completed'],
            Queue::pushed(DeliverWebhook::class)->map(fn (DeliverWebhook $job) => $job->payload['event'])->values()->all(),
        );
    }

    #[Test]
    public function comment_and_attachment_payloads_carry_the_record(): void
    {
        Webhook::factory()->for($this->organization)->create(['events' => ['comment.posted', 'attachment.uploaded']]);
        $comment = Comment::factory()->for($this->task)->create(['body' => 'Hello']);
        $attachment = Attachment::factory()->for($this->task)->create(['filename' => 'spec.pdf']);

        $this->listener->handleCommentPosted(new CommentPosted($comment, []));
        $this->listener->handleAttachmentUploaded(new AttachmentUploaded($attachment));

        Queue::assertPushed(DeliverWebhook::class, fn (DeliverWebhook $job) => $job->payload['event'] === 'comment.posted'
            && $job->payload['data']['id'] === $comment->id
            && $job->payload['data']['body'] === 'Hello');
        Queue::assertPushed(DeliverWebhook::class, fn (DeliverWebhook $job) => $job->payload['event'] === 'attachment.uploaded'
            && $job->payload['data']['id'] === $attachment->id
            && $job->payload['data']['filename'] === 'spec.pdf');
    }

    #[Test]
    public function member_joined_payloads_carry_the_user_without_secrets(): void
    {
        Webhook::factory()->for($this->organization)->create(['events' => ['member.joined']]);
        $membership = Membership::factory()->for($this->organization)->create();

        $this->listener->handleMemberJoined(new MemberJoined($membership));

        Queue::assertPushed(DeliverWebhook::class, fn (DeliverWebhook $job) => $job->payload['event'] === 'member.joined'
            && $job->payload['data']['id'] === $membership->id
            && $job->payload['data']['role'] === 'member'
            && $job->payload['data']['user'] === $membership->user->only(['id', 'name', 'email']));
    }

    #[Test]
    public function the_listener_queues_deliveries_for_endpoint_events(): void
    {
        Webhook::factory()->for($this->organization)->create(['events' => ['comment.posted']]);

        $this->actingAs($this->actor)->post("/tasks/{$this->task->id}/comments", ['body' => 'Looks good']);

        Queue::assertPushed(DeliverWebhook::class, fn (DeliverWebhook $job) => $job->payload['data']['body'] === 'Looks good');
    }
}
