<?php

namespace App\Listeners;

use App\Enums\AutomationTrigger;
use App\Events\TaskCompleted;
use App\Events\TaskCreated;
use App\Events\TaskMoved;
use App\Services\Automation;

/**
 * Runs in the same process as the event so the automation service can tell which events
 * its own rules raised.
 */
class RunAutomationRules
{
    public function __construct(private readonly Automation $automation) {}

    public function handleTaskCreated(TaskCreated $event): void
    {
        $this->automation->run(AutomationTrigger::TaskCreated, $event->task, $event->actor);
    }

    public function handleTaskMoved(TaskMoved $event): void
    {
        $this->automation->run(AutomationTrigger::TaskMoved, $event->task, $event->actor);
    }

    public function handleTaskCompleted(TaskCompleted $event): void
    {
        $this->automation->run(AutomationTrigger::TaskCompleted, $event->task, $event->actor);
    }
}
