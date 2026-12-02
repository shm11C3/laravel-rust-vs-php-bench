<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreTaskRequest;
use App\Http\Requests\UpdateTaskRequest;
use App\Http\Resources\ActivityResource;
use App\Http\Resources\TaskDetailResource;
use App\Http\Resources\TaskSummaryResource;
use App\Models\Attachment;
use App\Models\Column;
use App\Models\Comment;
use App\Models\Label;
use App\Models\Milestone;
use App\Models\Project;
use App\Models\Task;
use App\Models\TaskDependency;
use App\Models\User;
use App\Services\TaskBoard;
use App\Support\TaskFilters;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class TaskController extends Controller
{
    public function __construct(private readonly TaskBoard $board) {}

    public function index(Request $request, Project $project): Response
    {
        Gate::authorize('view', $project);

        $filters = TaskFilters::fromInput($request->query());

        $tasks = $filters->apply($project->tasks()->getQuery(), $request->user())
            ->withSummary()
            ->orderByDesc('number')
            ->paginate(25)
            ->withQueryString()
            ->through(fn (Task $task) => (new TaskSummaryResource($task))->resolve($request));

        return Inertia::render('Tasks/Index', [
            'project' => $project,
            'tasks' => $tasks,
            'filters' => (object) $filters->toArray(),
            'members' => $this->members($project),
            'labels' => $this->labels($project),
            'saved_filters' => $project->savedFilters()->whereBelongsTo($request->user())->orderBy('name')->get(),
            'custom_fields' => $project->customFields()->get(['id', 'name', 'kind', 'options']),
        ]);
    }

    public function create(Project $project): Response
    {
        Gate::authorize('create', [Task::class, $project]);

        return Inertia::render('Tasks/Create', [
            'project' => $project,
            'columns' => $this->columns($project),
            'members' => $this->members($project),
            'labels' => $this->labels($project),
            'milestones' => $this->milestones($project),
        ]);
    }

    public function store(StoreTaskRequest $request, Project $project): RedirectResponse
    {
        $task = $this->board->create($project, $request->user(), $request->taskAttributes(), $request->labelIds());

        return redirect()->route('tasks.show', $task)->with('success', "Task {$task->key} created.");
    }

    public function show(Request $request, Task $task): Response
    {
        Gate::authorize('view', $task);

        $user = $request->user();
        $project = $task->project;
        $watchers = $task->watchers()->orderBy('name')->get(['users.id', 'users.name']);

        return Inertia::render('Tasks/Show', [
            'task' => (new TaskDetailResource($task->loadDetail()))->resolve($request),
            'project' => $project->only(['id', 'key', 'name', 'organization_id', 'archived_at', 'visibility']),
            'subtasks' => TaskSummaryResource::collection(
                $task->subtasks()->withSummary()->orderBy('number')->get(),
            )->resolve($request),
            'checklist_items' => $task->checklistItems,
            'comments' => $task->comments()->with('author:id,name')->oldest('id')->get()->map(fn (Comment $comment) => [
                'id' => $comment->id,
                'body' => $comment->body,
                'user' => $comment->author->toRef(),
                'edited_at' => $comment->edited_at,
                'created_at' => $comment->created_at,
                'can_edit' => $user->can('update', $comment),
            ]),
            'attachments' => $task->attachments()->with('uploader:id,name')->oldest('id')->get()->map(fn (Attachment $attachment) => [
                'id' => $attachment->id,
                'filename' => $attachment->filename,
                'mime' => $attachment->mime,
                'size' => $attachment->size,
                'user' => $attachment->uploader->toRef(),
                'created_at' => $attachment->created_at,
                'can_delete' => $user->can('delete', $attachment),
            ]),
            'time_total_minutes' => (int) $task->timeEntries()->sum('minutes'),
            'watchers' => $watchers->map(fn (User $watcher) => $watcher->toRef()),
            'is_watching' => $watchers->contains('id', $user->id),
            'labels' => $this->labels($project),
            'columns' => $this->columns($project),
            'members' => $this->members($project),
            'milestones' => $this->milestones($project),
            'blocked_by' => $task->dependencies()->with('blocker.project:id,key')->orderBy('id')->get()
                ->map(fn (TaskDependency $dependency) => $this->dependency($dependency, $dependency->blocker)),
            'blocking' => $task->dependents()->with('task.project:id,key')->orderBy('id')->get()
                ->map(fn (TaskDependency $dependency) => $this->dependency($dependency, $dependency->task)),
            'custom_fields' => $task->customFieldEntries(),
            'activities' => ActivityResource::collection(
                $task->activities()->with('user:id,name')->latest()->latest('id')->limit(20)->get(),
            )->resolve($request),
            'can' => [
                'update' => $user->can('update', $task),
                'comment' => $user->can('comment', $task),
            ],
        ]);
    }

    public function edit(Request $request, Task $task): Response
    {
        Gate::authorize('update', $task);

        return Inertia::render('Tasks/Edit', [
            'task' => (new TaskDetailResource($task->loadDetail()))->resolve($request),
            'project' => $task->project,
            'members' => $this->members($task->project),
            'labels' => $this->labels($task->project),
            'milestones' => $this->milestones($task->project),
        ]);
    }

    public function update(UpdateTaskRequest $request, Task $task): RedirectResponse
    {
        $this->board->update($task, $request->user(), $request->taskAttributes());

        return redirect()->route('tasks.show', $task)->with('success', 'Task updated.');
    }

    public function destroy(Task $task): RedirectResponse
    {
        Gate::authorize('delete', $task);

        $this->board->delete($task);

        return redirect()->route('projects.show', $task->project_id)->with('success', 'Task deleted.');
    }

    /**
     * Open milestones a task can be put in.
     *
     * @return Collection<int, array{id: int, name: string}>
     */
    private function milestones(Project $project): Collection
    {
        return $project->milestones()->open()->inListOrder()->get()->map(fn (Milestone $milestone) => $milestone->toRef());
    }

    /**
     * @return array{id: int, task: array{id: int, key: string, title: string, completed_at: mixed}}
     */
    private function dependency(TaskDependency $dependency, Task $other): array
    {
        return [
            'id' => $dependency->id,
            'task' => [...$other->toRef(), 'completed_at' => $other->completed_at],
        ];
    }

    /**
     * @return Collection<int, array{id: int, name: string, position: int, wip_limit: int|null, is_done: bool}>
     */
    private function columns(Project $project): Collection
    {
        return $project->columns()->get()->map(fn (Column $column) => $column->only(['id', 'name', 'position', 'wip_limit', 'is_done']));
    }

    /**
     * @return Collection<int, array{id: int, name: string}>
     */
    private function members(Project $project): Collection
    {
        return $project->assignees()->get(['id', 'name'])->map(fn (User $user) => $user->toRef());
    }

    /**
     * @return Collection<int, array{id: int, name: string, color: string}>
     */
    private function labels(Project $project): Collection
    {
        return $project->labels()->orderBy('name')->get()->map(fn (Label $label) => $label->toRef());
    }
}
