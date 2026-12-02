<?php

namespace App\Http\Controllers;

use App\Models\Task;
use App\Models\TaskTemplate;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;

class TemplateTaskController extends Controller
{
    /**
     * Creates a task in the first column like the task form does, with the template's labels
     * that still exist and its checklist.
     */
    public function store(Request $request, TaskTemplate $template, TaskBoard $board): RedirectResponse
    {
        Gate::authorize('use', $template);

        $project = $template->project;

        $task = DB::transaction(function () use ($request, $template, $project, $board): Task {
            $labelIds = $project->labels()->whereKey($template->label_ids)->pluck('id')->all();

            $task = $board->create($project, $request->user(), $template->taskAttributes(), $labelIds);

            $task->checklistItems()->createMany(array_map(
                fn (string $body, int $position) => ['body' => $body, 'position' => $position, 'is_done' => false],
                $template->checklist,
                array_keys($template->checklist),
            ));

            return $task;
        });

        return redirect()->route('tasks.show', $task)->with('success', "Task {$task->key} created from {$template->name}.");
    }
}
