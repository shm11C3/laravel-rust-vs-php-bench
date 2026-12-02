<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreTaskDependencyRequest;
use App\Models\Task;
use App\Models\TaskDependency;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;

class TaskDependencyController extends Controller
{
    public function store(StoreTaskDependencyRequest $request, Task $task): RedirectResponse
    {
        $task->dependencies()->create(['blocked_by_id' => $request->blockedById()]);

        return redirect()->route('tasks.show', $task)->with('success', 'Dependency added.');
    }

    /**
     * Redirects to the blocked task, whichever side the dependency was removed from.
     */
    public function destroy(TaskDependency $taskDependency): RedirectResponse
    {
        Gate::authorize('delete', $taskDependency);

        $taskDependency->delete();

        return redirect()->route('tasks.show', $taskDependency->task_id)->with('success', 'Dependency removed.');
    }
}
