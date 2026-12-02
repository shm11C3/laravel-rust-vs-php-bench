<?php

namespace App\Listeners;

use App\Enums\WebhookEvent;
use App\Events\AttachmentUploaded;
use App\Events\CommentPosted;
use App\Events\MemberJoined;
use App\Events\TaskAssigned;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Events\TaskUpdated;
use App\Jobs\DeliverWebhook;
use App\Models\Task;
use App\Models\Webhook;

/**
 * Queues a delivery to every enabled webhook of the organization subscribed to the event.
 * The payload's data is the subject record serialized like page props.
 */
class QueueWebhookDeliveries
{
    public function handleTaskCreated(TaskCreated $event): void
    {
        $this->deliverTask(WebhookEvent::TaskCreated, $event->task);
    }

    public function handleTaskUpdated(TaskUpdated $event): void
    {
        $this->deliverTask(WebhookEvent::TaskUpdated, $event->task);
    }

    public function handleTaskMoved(TaskMoved $event): void
    {
        $this->deliverTask(WebhookEvent::TaskMoved, $event->task);
    }

    public function handleTaskAssigned(TaskAssigned $event): void
    {
        $this->deliverTask(WebhookEvent::TaskAssigned, $event->task);
    }

    public function handleTaskCompleted(TaskCompleted $event): void
    {
        $this->deliverTask(WebhookEvent::TaskCompleted, $event->task);
    }

    public function handleCommentPosted(CommentPosted $event): void
    {
        $comment = $event->comment;

        $this->deliver($comment->task->project->organization_id, WebhookEvent::CommentPosted, $comment->attributesToArray());
    }

    public function handleAttachmentUploaded(AttachmentUploaded $event): void
    {
        $attachment = $event->attachment;

        $this->deliver($attachment->task->project->organization_id, WebhookEvent::AttachmentUploaded, $attachment->attributesToArray());
    }

    public function handleMemberJoined(MemberJoined $event): void
    {
        $membership = $event->membership;

        $this->deliver($membership->organization_id, WebhookEvent::MemberJoined, [
            ...$membership->attributesToArray(),
            'user' => $membership->user->only(['id', 'name', 'email']),
        ]);
    }

    private function deliverTask(WebhookEvent $event, Task $task): void
    {
        $this->deliver($task->project->organization_id, $event, [...$task->attributesToArray(), 'key' => $task->key]);
    }

    /**
     * @param  array<string, mixed>  $data
     */
    private function deliver(int $organizationId, WebhookEvent $event, array $data): void
    {
        $webhooks = Webhook::query()
            ->where('organization_id', $organizationId)
            ->where('enabled', true)
            ->whereJsonContains('events', $event->value)
            ->get();

        $payload = ['event' => $event->value, 'occurred_at' => now()->toJSON(), 'data' => $data];

        foreach ($webhooks as $webhook) {
            DeliverWebhook::dispatch($webhook, $payload);
        }
    }
}
