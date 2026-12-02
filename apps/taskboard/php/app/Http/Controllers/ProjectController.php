<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreProjectRequest;
use App\Http\Requests\UpdateProjectRequest;
use App\Http\Resources\TaskSummaryResource;
use App\Models\Column;
use App\Models\Label;
use App\Models\Organization;
use App\Models\Project;
use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class ProjectController extends Controller
{
    public function index(Request $request, Organization $organization): Response
    {
        Gate::authorize('viewAny', [Project::class, $organization]);

        $archived = $request->boolean('archived');

        $projects = $organization->projects()
            ->visibleTo($request->user())
            ->archived($archived)
            ->withOpenTasksCount()
            ->with('lead:id,name')
            ->orderBy('name')
            ->get();

        return Inertia::render('Projects/Index', [
            'organization' => $organization,
            'projects' => $projects,
            'archived' => $archived,
        ]);
    }

    public function create(Organization $organization): Response
    {
        Gate::authorize('create', [Project::class, $organization]);

        return Inertia::render('Projects/Create', [
            'organization' => $organization,
            'members' => $this->organizationMembers($organization),
        ]);
    }

    public function store(StoreProjectRequest $request, Organization $organization): RedirectResponse
    {
        $user = $request->user();

        $project = DB::transaction(function () use ($request, $organization, $user) {
            $project = $organization->projects()->create([
                ...$request->validated(),
                'lead_id' => $request->validated('lead_id') ?? $user->id,
                'next_task_number' => 1,
            ]);

            $project->columns()->createMany(Project::DEFAULT_COLUMNS);

            if ($project->isPrivate()) {
                $project->members()->attach($user);
            }

            $project->audit('created', $project->only(['key', 'name']));

            return $project;
        });

        return redirect()->route('projects.show', $project)->with('success', 'Project created.');
    }

    public function show(Request $request, Project $project): Response
    {
        Gate::authorize('view', $project);

        $project->load('organization:id,name');

        $columns = $project->columns()
            ->with(['tasks' => fn ($query) => $query->withSummary()])
            ->get()
            ->map(fn (Column $column) => [
                'id' => $column->id,
                'name' => $column->name,
                'position' => $column->position,
                'wip_limit' => $column->wip_limit,
                'is_done' => $column->is_done,
                'tasks' => TaskSummaryResource::collection($column->tasks)->resolve($request),
            ]);

        return Inertia::render('Projects/Show', [
            'project' => $project,
            'columns' => $columns,
            'labels' => $project->labels()->orderBy('name')->get()->map(fn (Label $label) => $label->toRef()),
            'members' => $project->viewers()->get()->map(fn (User $user) => $user->toRef()),
            'can' => [
                'update' => $request->user()->can('writeTasks', $project),
                'manage' => $request->user()->can('archive', $project),
            ],
        ]);
    }

    public function edit(Project $project): Response
    {
        Gate::authorize('update', $project);

        return Inertia::render('Projects/Edit', [
            'project' => $project,
            'members' => $this->organizationMembers($project->organization),
        ]);
    }

    public function update(UpdateProjectRequest $request, Project $project): RedirectResponse
    {
        $project->update($request->validated());

        return redirect()->route('projects.show', $project)->with('success', 'Project updated.');
    }

    public function destroy(Project $project): RedirectResponse
    {
        Gate::authorize('delete', $project);

        DB::transaction(function () use ($project) {
            $project->delete();
            $project->audit('deleted', $project->only(['key', 'name']));
        });

        return redirect()
            ->route('organizations.projects.index', $project->organization_id)
            ->with('success', 'Project deleted.');
    }

    /**
     * @return Collection<int, array{id: int, name: string}>
     */
    private function organizationMembers(Organization $organization): Collection
    {
        return $organization->members()
            ->orderBy('name')
            ->get(['users.id', 'users.name'])
            ->map(fn (User $user) => $user->toRef());
    }
}
