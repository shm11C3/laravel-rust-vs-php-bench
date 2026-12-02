<?php

namespace Tests\Feature\Listeners;

use App\Enums\NotificationKind;
use App\Events\CommentEdited;
use App\Events\CommentPosted;
use App\Events\TaskAssigned;
use App\Listeners\SendNotifications;
use App\Mail\MentionedMail;
use App\Mail\TaskAssignedMail;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Task;
use App\Models\User;
use App\Models\UserNotification;
use Illuminate\Support\Facades\Mail;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class SendNotificationsTest extends TestCase
{
    private Organization $organization;

    private Task $task;

    private User $actor;

    private SendNotifications $listener;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        $this->organization = Organization::factory()->create();
        $this->task = $this->taskIn($this->projectIn($this->organization, ['key' => 'WEB']), ['title' => 'Fix login']);
        $this->actor = $this->memberOf($this->organization, attributes: ['name' => 'Ada']);
        $this->listener = new SendNotifications;
    }

    #[Test]
    public function the_new_assignee_is_notified_and_mailed(): void
    {
        $assignee = $this->memberOf($this->organization);

        $this->listener->handleTaskAssigned(new TaskAssigned($this->task, $this->actor, null, $assignee->id));

        $notification = UserNotification::sole();
        $this->assertSame($assignee->id, $notification->user_id);
        $this->assertSame(NotificationKind::TaskAssigned, $notification->kind);
        $this->assertSame($this->task->id, $notification->task_id);
        $this->assertEquals(['task_key' => "WEB-{$this->task->number}", 'task_title' => 'Fix login', 'actor_name' => 'Ada'], $notification->data);
        Mail::assertSent(TaskAssignedMail::class, fn (TaskAssignedMail $mail) => $mail->hasTo($assignee->email)
            && $mail->task->is($this->task)
            && $mail->actor->is($this->actor));
    }

    #[Test]
    public function assigning_yourself_or_nobody_sends_nothing(): void
    {
        $this->listener->handleTaskAssigned(new TaskAssigned($this->task, $this->actor, null, $this->actor->id));
        $this->listener->handleTaskAssigned(new TaskAssigned($this->task, $this->actor, $this->actor->id, null));

        $this->assertDatabaseCount('user_notifications', 0);
        Mail::assertNothingOutgoing();
    }

    #[Test]
    public function mentioned_people_and_other_watchers_hear_about_a_comment(): void
    {
        $mentioned = $this->memberOf($this->organization);
        $watcher = $this->memberOf($this->organization);
        $this->task->watchers()->attach([$this->actor->id, $mentioned->id, $watcher->id]);
        $comment = Comment::factory()->for($this->task)->for($this->actor, 'author')->create(['body' => str_repeat('x', 120)]);

        $this->listener->handleCommentPosted(new CommentPosted($comment, [$mentioned->id]));

        $mention = UserNotification::query()->where('user_id', $mentioned->id)->sole();
        $this->assertSame(NotificationKind::Mentioned, $mention->kind);
        $this->assertSame(str_repeat('x', 100).'...', $mention->data['excerpt']);
        $this->assertSame('Ada', $mention->data['actor_name']);

        $commented = UserNotification::query()->where('user_id', $watcher->id)->sole();
        $this->assertSame(NotificationKind::Commented, $commented->kind);
        $this->assertSame(str_repeat('x', 100).'...', $commented->data['excerpt']);

        $this->assertFalse(UserNotification::query()->where('user_id', $this->actor->id)->exists());
        Mail::assertSent(MentionedMail::class, 1);
        Mail::assertSent(MentionedMail::class, fn (MentionedMail $mail) => $mail->hasTo($mentioned->email) && $mail->comment->is($comment));
    }

    #[Test]
    public function an_edit_notifies_only_the_newly_mentioned(): void
    {
        $newlyMentioned = $this->memberOf($this->organization);
        $watcher = $this->memberOf($this->organization);
        $this->task->watchers()->attach($watcher);
        $comment = Comment::factory()->for($this->task)->for($this->actor, 'author')->create(['body' => 'Short']);

        $this->listener->handleCommentEdited(new CommentEdited($comment, [$newlyMentioned->id]));

        $notification = UserNotification::sole();
        $this->assertSame($newlyMentioned->id, $notification->user_id);
        $this->assertSame(NotificationKind::Mentioned, $notification->kind);
        $this->assertSame('Short', $notification->data['excerpt']);
        Mail::assertSent(MentionedMail::class, fn (MentionedMail $mail) => $mail->hasTo($newlyMentioned->email));
    }

    #[Test]
    public function the_listener_notifies_on_assignment_through_the_endpoint(): void
    {
        $assignee = $this->memberOf($this->organization);

        $this->actingAs($this->actor)->put("/tasks/{$this->task->id}/assignment", ['assignee_id' => $assignee->id]);

        $this->assertDatabaseHas('user_notifications', ['user_id' => $assignee->id, 'kind' => NotificationKind::TaskAssigned]);
        Mail::assertSent(TaskAssignedMail::class);
    }
}
