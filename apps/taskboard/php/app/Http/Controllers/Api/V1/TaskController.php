<?php

namespace App\Http\Controllers\Api\V1;

use App\Http\Controllers\Controller;
use App\Http\Requests\Api\PatchTaskRequest;
use App\Http\Requests\StoreTaskRequest;
use App\Http\Resources\TaskDetailResource;
use App\Http\Resources\TaskSummaryResource;
use App\Models\Project;
use App\Models\Task;
use App\Services\TaskBoard;
use App\Support\TaskFilters;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Support\Facades\Gate;

class TaskController extends Controller
{
    public function __construct(private readonly TaskBoard $board) {}

    /**
     * The web task list: same filters, same order, 25 per page.
     *
     * @return LengthAwarePaginator<int, array<array-key, mixed>>
     */
    public function index(Request $request, Project $project): LengthAwarePaginator
    {
        Gate::authorize('view', $project);

        return TaskFilters::fromInput($request->query())
            ->apply($project->tasks()->getQuery(), $request->user())
            ->withSummary()
            ->orderByDesc('number')
            ->paginate(25)
            ->withQueryString()
            ->through(fn (Task $task) => (new TaskSummaryResource($task))->resolve($request));
    }

    public function store(StoreTaskRequest $request, Project $project): JsonResponse
    {
        $task = $this->board->create($project, $request->user(), $request->taskAttributes(), $request->labelIds());

        return (new TaskSummaryResource($task->loadSummary()))->response()->setStatusCode(201);
    }

    public function show(Task $task): TaskDetailResource
    {
        Gate::authorize('view', $task);

        return new TaskDetailResource($task->loadDetail());
    }

    public function update(PatchTaskRequest $request, Task $task): TaskDetailResource
    {
        $this->board->update($task, $request->user(), $request->taskAttributes());

        return new TaskDetailResource($task->loadDetail());
    }

    public function destroy(Task $task): Response
    {
        Gate::authorize('delete', $task);

        $this->board->delete($task);

        return response()->noContent();
    }
}
