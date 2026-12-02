<?php

namespace App\Jobs;

use App\Mail\ExportReadyMail;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Support\TaskCsv;
use App\Support\TaskFilters;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;

/**
 * Writes the project's tasks (subtasks included, by number) to a CSV file on the local disk
 * and mails it to the person who asked for it.
 */
class ExportTasks implements ShouldQueue
{
    use Queueable;

    /**
     * @param  string  $status  open, done or all
     */
    public function __construct(public Project $project, public User $requester, public string $status) {}

    public function handle(): void
    {
        $tasks = TaskFilters::fromInput(['status' => $this->status])
            ->apply($this->project->tasks()->getQuery(), $this->requester)
            ->with(['project:id,key', 'column:id,name', 'assignee:id,name', 'labels:id,name'])
            ->orderBy('number')
            ->get();

        $path = sprintf('exports/%s-%s.csv', $this->project->key, now()->format('YmdHis'));

        Storage::disk('local')->put($path, TaskCsv::document($tasks->map(fn (Task $task) => [
            'key' => $task->key,
            'title' => $task->title,
            'column' => $task->column->name,
            'priority' => $task->priority->value,
            'assignee' => $task->assignee?->name,
            'due_on' => $task->due_on?->toDateString(),
            'estimate_minutes' => $task->estimate_minutes,
            'completed_at' => $task->completed_at,
            'labels' => $task->labels->pluck('name')->all(),
        ])));

        Mail::to($this->requester)->send(new ExportReadyMail($this->project, $path));
    }
}
