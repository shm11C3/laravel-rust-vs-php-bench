<?php

namespace App\Http\Controllers;

use App\Enums\Role;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Models\User;
use App\Support\TimeReport;
use App\Support\Workload;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class WorkloadReportController extends Controller
{
    /**
     * Open tasks (subtasks included) in the organization's active projects, per non-guest member.
     */
    public function show(Request $request, Organization $organization): Response
    {
        Gate::authorize('viewReports', $organization);

        $members = $organization->members()->wherePivot('role', '!=', Role::Guest)->get();
        $projects = $organization->projects()->archived(false)->get(['id', 'key', 'name'])->keyBy('id');

        $tasks = Task::query()
            ->open()
            ->whereIn('project_id', $projects->keys())
            ->get(['assignee_id', 'project_id', 'due_on', 'estimate_minutes'])
            ->map(fn (Task $task) => [
                'assignee_id' => $task->assignee_id,
                'project_id' => $task->project_id,
                'due_on' => $task->due_on?->toDateString(),
                'estimate_minutes' => $task->estimate_minutes,
            ])
            ->all();

        $rows = Workload::rows(
            $members->map(fn (User $user) => ['id' => $user->id, 'name' => $user->name, 'today' => $user->today()->toDateString()])->all(),
            $tasks,
            $projects->map(fn (Project $project) => $project->name)->all(),
        );

        $members = $members->keyBy('id');

        return Inertia::render('Reports/Workload', [
            'organization' => $organization,
            'rows' => array_map(fn (array $row) => [
                'user' => $members[$row['user_id']]->toRef(),
                'open_tasks' => $row['open_tasks'],
                'overdue_tasks' => $row['overdue_tasks'],
                'estimate_minutes' => $row['estimate_minutes'],
                'estimate_formatted' => TimeReport::format($row['estimate_minutes']),
                'projects' => array_map(fn (array $project) => [
                    ...$projects[$project['id']]->only(['id', 'key', 'name']),
                    'open_tasks' => $project['open_tasks'],
                ], $row['projects']),
            ], $rows),
            'unassigned' => Workload::unassigned($tasks, $request->user()->today()->toDateString()),
        ]);
    }
}
