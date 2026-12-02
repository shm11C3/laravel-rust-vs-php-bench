<?php

namespace App\Http\Controllers;

use App\Http\Resources\TaskSummaryResource;
use App\Models\Comment;
use App\Models\Organization;
use App\Models\Project;
use App\Models\Task;
use App\Support\Excerpt;
use App\Support\TaskFilters;
use App\Support\TaskKey;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class SearchController extends Controller
{
    private const LIMIT = 20;

    /**
     * Searches the projects the user can see in the organization, archived ones included.
     * Queries shorter than 2 or longer than 100 characters return nothing.
     */
    public function index(Request $request, Organization $organization): Response
    {
        Gate::authorize('view', $organization);

        $q = trim((string) $request->query('q', ''));
        $searchable = mb_strlen($q) >= 2 && mb_strlen($q) <= 100;
        $projects = Project::query()->whereBelongsTo($organization)->visibleTo($request->user())->select('id');

        return Inertia::render('Search/Index', [
            'organization' => $organization,
            'q' => $request->has('q') ? $q : null,
            'tasks' => $searchable ? $this->tasks($request, $projects, $q) : [],
            'projects' => $searchable ? $this->projects($projects, $q) : [],
            'comments' => $searchable ? $this->comments($projects, $q) : [],
        ]);
    }

    /**
     * Title or description contains the query, or the query is the task's key ("WEB-12").
     *
     * @param  Builder<Project>  $projects
     * @return list<array<string, mixed>>
     */
    private function tasks(Request $request, Builder $projects, string $q): array
    {
        $pattern = $this->pattern($q);

        return Task::query()
            ->whereIn('project_id', $projects)
            ->where(fn (Builder $query) => $query
                ->whereLike('title', $pattern, caseSensitive: false)
                ->orWhereLike('description', $pattern, caseSensitive: false)
                ->when(TaskKey::parse($q), fn (Builder $query, array $key) => $query->orWhere(fn (Builder $query) => $query
                    ->where('number', $key['number'])
                    ->whereIn('project_id', Project::query()->select('id')->where('key', $key['key'])))))
            ->withSummary()
            ->with('project:id,key,name')
            ->latest()
            ->latest('id')
            ->limit(self::LIMIT)
            ->get()
            ->map(fn (Task $task) => [
                ...(new TaskSummaryResource($task))->resolve($request),
                'project' => $task->project->only(['id', 'key', 'name']),
            ])
            ->all();
    }

    /**
     * @param  Builder<Project>  $projects
     * @return list<array{id: int, key: string, name: string}>
     */
    private function projects(Builder $projects, string $q): array
    {
        $pattern = $this->pattern($q);

        return Project::query()
            ->whereIn('id', $projects)
            ->where(fn (Builder $query) => $query
                ->whereLike('name', $pattern, caseSensitive: false)
                ->orWhereLike('key', $pattern, caseSensitive: false))
            ->latest()
            ->latest('id')
            ->limit(self::LIMIT)
            ->get(['id', 'key', 'name'])
            ->map(fn (Project $project) => $project->only(['id', 'key', 'name']))
            ->all();
    }

    /**
     * @param  Builder<Project>  $projects
     * @return list<array<string, mixed>>
     */
    private function comments(Builder $projects, string $q): array
    {
        return Comment::query()
            ->whereIn('task_id', Task::query()->select('id')->whereIn('project_id', $projects))
            ->whereLike('body', $this->pattern($q), caseSensitive: false)
            ->with(['author:id,name', 'task.project:id,key'])
            ->latest()
            ->latest('id')
            ->limit(self::LIMIT)
            ->get()
            ->map(fn (Comment $comment) => [
                'id' => $comment->id,
                'excerpt' => Excerpt::around($comment->body, $q),
                'task' => $comment->task->toRef(),
                'user' => $comment->author->toRef(),
                'created_at' => $comment->created_at,
            ])
            ->all();
    }

    private function pattern(string $q): string
    {
        return '%'.TaskFilters::escapeLike($q).'%';
    }
}
