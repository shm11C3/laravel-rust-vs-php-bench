<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreMilestoneRequest;
use App\Http\Requests\UpdateMilestoneRequest;
use App\Http\Resources\MilestoneResource;
use App\Http\Resources\TaskSummaryResource;
use App\Models\Milestone;
use App\Models\Project;
use App\Models\Task;
use App\Support\Burndown;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class MilestoneController extends Controller
{
    public function index(Request $request, Project $project): Response
    {
        Gate::authorize('viewAny', [Milestone::class, $project]);

        return Inertia::render('Milestones/Index', [
            'project' => $project,
            'milestones' => MilestoneResource::collection(
                $project->milestones()->withProgress()->inListOrder()->get(),
            )->resolve($request),
        ]);
    }

    public function store(StoreMilestoneRequest $request, Project $project): RedirectResponse
    {
        $project->milestones()->create($request->validated());

        return redirect()->route('projects.milestones.index', $project)->with('success', 'Milestone created.');
    }

    public function show(Request $request, Milestone $milestone): Response
    {
        Gate::authorize('view', $milestone);

        $user = $request->user();
        $timezone = $user->timezone ?: 'UTC';
        $tasks = $milestone->tasks()->withSummary()->orderBy('number')->get();

        return Inertia::render('Milestones/Show', [
            'project' => $milestone->project->only(['id', 'key', 'name', 'organization_id', 'archived_at', 'visibility']),
            'milestone' => (new MilestoneResource($milestone->loadProgress()))->resolve($request),
            'tasks' => TaskSummaryResource::collection($tasks)->resolve($request),
            'burndown' => Burndown::series(
                $milestone->starts_on?->toDateString(),
                $milestone->due_on?->toDateString(),
                $user->today()->toDateString(),
                $tasks->map(fn (Task $task) => [
                    'created_on' => $task->created_at->setTimezone($timezone)->toDateString(),
                    'completed_on' => $task->completed_at?->setTimezone($timezone)->toDateString(),
                ])->all(),
            ),
        ]);
    }

    public function update(UpdateMilestoneRequest $request, Milestone $milestone): RedirectResponse
    {
        $milestone->update($request->validated());

        return redirect()->route('milestones.show', $milestone)->with('success', 'Milestone updated.');
    }

    /**
     * The milestone's tasks are kept; the foreign key clears their milestone_id.
     */
    public function destroy(Milestone $milestone): RedirectResponse
    {
        Gate::authorize('delete', $milestone);

        $milestone->delete();

        return redirect()->route('projects.milestones.index', $milestone->project_id)->with('success', 'Milestone deleted.');
    }
}
