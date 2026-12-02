<?php

namespace App\Listeners;

use App\Enums\NotificationKind;
use App\Events\CommentEdited;
use App\Events\CommentPosted;
use App\Events\TaskAssigned;
use App\Mail\MentionedMail;
use App\Mail\TaskAssignedMail;
use App\Models\Comment;
use App\Models\User;
use App\Models\UserNotification;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Support\Facades\Mail;

class SendNotifications implements ShouldQueue
{
    /**
     * Nobody is notified about assigning a task to themselves.
     */
    public function handleTaskAssigned(TaskAssigned $event): void
    {
        $assignee = $event->toUserId === $event->actor->id ? null : User::find($event->toUserId);

        if ($assignee === null) {
            return;
        }

        UserNotification::send($assignee->id, NotificationKind::TaskAssigned, $event->task, $event->actor);
        Mail::to($assignee)->send(new TaskAssignedMail($event->task, $event->actor));
    }

    /**
     * Mentioned people get a notification and a mail; the other watchers, except the author,
     * get a notification.
     */
    public function handleCommentPosted(CommentPosted $event): void
    {
        $comment = $event->comment;

        $this->notifyMentioned($comment, $event->mentionedUserIds);

        $watcherIds = $comment->task->watchers()
            ->whereKeyNot([$comment->user_id, ...$event->mentionedUserIds])
            ->pluck('users.id');

        foreach ($watcherIds as $watcherId) {
            UserNotification::send($watcherId, NotificationKind::Commented, $comment->task, $comment->author, $comment->excerpt());
        }
    }

    public function handleCommentEdited(CommentEdited $event): void
    {
        $this->notifyMentioned($event->comment, $event->newlyMentionedUserIds);
    }

    /**
     * @param  list<int>  $userIds
     */
    private function notifyMentioned(Comment $comment, array $userIds): void
    {
        foreach (User::query()->findMany($userIds) as $user) {
            UserNotification::send($user->id, NotificationKind::Mentioned, $comment->task, $comment->author, $comment->excerpt());
            Mail::to($user)->send(new MentionedMail($comment));
        }
    }
}
