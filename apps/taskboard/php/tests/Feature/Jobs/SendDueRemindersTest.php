<?php

namespace Tests\Feature\Jobs;

use App\Enums\AutomationTrigger;
use App\Enums\NotificationKind;
use App\Enums\Priority;
use App\Jobs\SendDueReminders;
use App\Mail\DueReminderMail;
use App\Models\AutomationRule;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use App\Models\UserNotification;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Mail;
use PHPUnit\Framework\Attributes\Test;
use Tests\TestCase;

class SendDueRemindersTest extends TestCase
{
    private Organization $organization;

    private Project $project;

    private User $assignee;

    protected function setUp(): void
    {
        parent::setUp();

        Mail::fake();
        Carbon::setTestNow('2026-12-02 08:00:00');
        $this->organization = Organization::factory()->create();
        $this->project = $this->projectIn($this->organization, ['key' => 'WEB']);
        $this->assignee = $this->memberOf($this->organization);
    }

    #[Test]
    public function assignees_of_open_tasks_due_tomorrow_are_reminded(): void
    {
        $due = $this->taskIn($this->project, ['title' => 'Ship it', 'assignee_id' => $this->assignee->id, 'due_on' => '2026-12-03']);
        $this->taskIn($this->project, ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-02']);
        $this->taskIn($this->project, ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-04']);
        $this->taskIn($this->project, ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-03', 'completed_at' => now()]);
        $this->taskIn($this->project, ['due_on' => '2026-12-03']);
        $this->taskIn($this->projectIn($this->organization, ['archived_at' => now()]), ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-03']);

        app()->call([new SendDueReminders, 'handle']);

        $notification = UserNotification::sole();
        $this->assertSame($this->assignee->id, $notification->user_id);
        $this->assertSame(NotificationKind::DueSoon, $notification->kind);
        $this->assertSame($due->id, $notification->task_id);
        $this->assertEquals(['task_key' => "WEB-{$due->number}", 'task_title' => 'Ship it', 'actor_name' => null], $notification->data);
        Mail::assertSent(DueReminderMail::class, 1);
        Mail::assertSent(DueReminderMail::class, fn (DueReminderMail $mail) => $mail->hasTo($this->assignee->email) && $mail->task->is($due));
    }

    #[Test]
    public function tomorrow_is_in_the_assignees_timezone(): void
    {
        $this->assignee->update(['timezone' => 'Pacific/Honolulu']); // still Tuesday evening there
        $dueWednesday = $this->taskIn($this->project, ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-02']);
        $this->taskIn($this->project, ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-03']);

        app()->call([new SendDueReminders, 'handle']);

        $this->assertSame($dueWednesday->id, UserNotification::sole()->task_id);
    }

    #[Test]
    public function due_soon_rules_run_as_the_assignee(): void
    {
        $task = $this->taskIn($this->project, ['assignee_id' => $this->assignee->id, 'due_on' => '2026-12-03']);
        AutomationRule::factory()->for($this->project)->create([
            'trigger' => AutomationTrigger::DueSoon,
            'actions' => [['type' => 'set_priority', 'value' => 'urgent'], ['type' => 'post_comment', 'value' => 'Due tomorrow!']],
        ]);
        AutomationRule::factory()->for($this->project)->create([
            'trigger' => AutomationTrigger::TaskCreated,
            'actions' => [['type' => 'set_priority', 'value' => 'low']],
        ]);

        app()->call([new SendDueReminders, 'handle']);

        $this->assertSame(Priority::Urgent, $task->fresh()->priority);
        $comment = Comment::sole();
        $this->assertSame($this->assignee->id, $comment->user_id);
        $this->assertSame('Due tomorrow!', $comment->body);
    }
}
