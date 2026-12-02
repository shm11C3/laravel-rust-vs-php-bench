<?php

namespace App\Http\Controllers;

use App\Http\Resources\NotificationResource;
use App\Http\Resources\TaskSummaryResource;
use App\Models\Membership;
use App\Models\Project;
use App\Models\Task;
use App\Models\UserNotification;
use App\Support\TaskFilters;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection as EloquentCollection;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

class DashboardController extends Controller
{
    public function __invoke(Request $request): Response
    {
        $user = $request->user();
        $today = $user->today();

        $myOpenTasks = fn (): Builder => Task::query()
            ->open()
            ->whereBelongsTo($user, 'assignee')
            ->whereIn('project_id', Project::query()->visibleTo($user)->select('id'))
            ->withSummary()
            ->with('project:id,key,name')
            ->orderByRaw('due_on is null')
            ->orderBy('due_on')
            ->orderBy('id');

        return Inertia::render('Dashboard', [
            'assigned' => $this->tasks($request, $myOpenTasks()->limit(20)->get()),
            'overdue' => $this->tasks($request, $myOpenTasks()->whereDate('due_on', '<', $today)->get()),
            'due_this_week' => $this->tasks($request, $myOpenTasks()
                ->whereBetween('due_on', [$today->toDateString(), TaskFilters::endOfWeek($today)->toDateString()])
                ->get()),
            'notifications' => $user->notifications()
                ->with('task.project:id,key')
                ->latest()
                ->latest('id')
                ->limit(5)
                ->get()
                ->map(fn (UserNotification $notification) => (new NotificationResource($notification))->resolve($request)),
            'organizations' => $user->memberships()
                ->with('organization:id,name')
                ->get()
                ->sortBy('organization.name', SORT_NATURAL | SORT_FLAG_CASE)
                ->map(fn (Membership $membership) => [
                    'id' => $membership->organization->id,
                    'name' => $membership->organization->name,
                    'role' => $membership->role,
                ])
                ->values(),
        ]);
    }

    /**
     * @param  EloquentCollection<int, Task>  $tasks
     * @return list<array<string, mixed>>
     */
    private function tasks(Request $request, EloquentCollection $tasks): array
    {
        return $tasks->map(fn (Task $task) => [
            ...(new TaskSummaryResource($task))->resolve($request),
            'project' => $task->project->only(['id', 'key', 'name']),
        ])->values()->all();
    }
}
