<?php

namespace App\Listeners;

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
use App\Models\Activity;
use App\Models\Task;

class RecordActivity
{
    public function handleTaskCreated(TaskCreated $event): void
    {
        $this->record($event->task, $event->actor->id, ActivityKind::TaskCreated);
    }

    public function handleTaskUpdated(TaskUpdated $event): void
    {
        $this->record($event->task, $event->actor->id, ActivityKind::TaskUpdated, ['changes' => $event->changes]);
    }

    public function handleTaskMoved(TaskMoved $event): void
    {
        $this->record($event->task, $event->actor->id, ActivityKind::TaskMoved, [
            'from_column' => $event->fromColumnId,
            'to_column' => $event->toColumnId,
        ]);
    }

    public function handleTaskAssigned(TaskAssigned $event): void
    {
        $this->record($event->task, $event->actor->id, ActivityKind::TaskAssigned, [
            'from' => $event->fromUserId,
            'to' => $event->toUserId,
        ]);
    }

    public function handleTaskCompleted(TaskCompleted $event): void
    {
        $this->record($event->task, $event->actor->id, ActivityKind::TaskCompleted);
    }

    public function handleTaskReopened(TaskReopened $event): void
    {
        $this->record($event->task, $event->actor->id, ActivityKind::TaskReopened);
    }

    public function handleCommentPosted(CommentPosted $event): void
    {
        $comment = $event->comment;

        $this->record($comment->task, $comment->user_id, ActivityKind::CommentPosted, ['comment_id' => $comment->id]);
    }

    public function handleAttachmentUploaded(AttachmentUploaded $event): void
    {
        $attachment = $event->attachment;

        $this->record($attachment->task, $attachment->user_id, ActivityKind::AttachmentUploaded, [
            'attachment_id' => $attachment->id,
            'filename' => $attachment->filename,
        ]);
    }

    /**
     * Joining happens at the organization level, so the entry has no project or task.
     */
    public function handleMemberJoined(MemberJoined $event): void
    {
        Activity::create([
            'organization_id' => $event->membership->organization_id,
            'user_id' => $event->membership->user_id,
            'kind' => ActivityKind::MemberJoined,
            'properties' => [],
        ]);
    }

    /**
     * @param  array<string, mixed>  $properties
     */
    private function record(Task $task, int $userId, ActivityKind $kind, array $properties = []): void
    {
        $task->activities()->create([
            'organization_id' => $task->project->organization_id,
            'project_id' => $task->project_id,
            'user_id' => $userId,
            'kind' => $kind,
            'properties' => $properties,
        ]);
    }
}
