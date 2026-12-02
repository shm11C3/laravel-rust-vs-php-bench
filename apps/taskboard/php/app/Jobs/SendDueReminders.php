<?php

namespace App\Jobs;

use App\Enums\AutomationTrigger;
use App\Enums\NotificationKind;
use App\Mail\DueReminderMail;
use App\Models\Task;
use App\Models\UserNotification;
use App\Services\Automation;
use Carbon\CarbonImmutable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\Mail;

/**
 * Reminds assignees of open tasks due tomorrow (in the assignee's timezone) and runs the
 * due_soon automation rules for those tasks, acting as the assignee. Archived projects are skipped.
 */
class SendDueReminders implements ShouldQueue
{
    use Queueable;

    public function handle(Automation $automation): void
    {
        $today = CarbonImmutable::now('UTC')->startOfDay();

        // Across timezones, "tomorrow" is somewhere between today and the day after tomorrow in UTC.
        $candidates = Task::query()
            ->open()
            ->whereNotNull('assignee_id')
            ->whereBetween('due_on', [$today->toDateString(), $today->addDays(2)->toDateString()])
            ->whereHas('project', fn (Builder $query) => $query->archived(false))
            ->with(['project', 'assignee'])
            ->orderBy('id')
            ->get();

        foreach ($candidates as $task) {
            if ($task->due_on->toDateString() !== $task->assignee->today()->addDay()->toDateString()) {
                continue;
            }

            UserNotification::send($task->assignee_id, NotificationKind::DueSoon, $task, null);
            Mail::to($task->assignee)->send(new DueReminderMail($task));

            $automation->run(AutomationTrigger::DueSoon, $task, $task->assignee);
        }
    }
}
