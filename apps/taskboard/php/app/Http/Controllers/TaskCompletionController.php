<?php

namespace App\Http\Controllers;

use App\Models\Task;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

class TaskCompletionController extends Controller
{
    public function __construct(private readonly TaskBoard $board) {}

    public function store(Request $request, Task $task): RedirectResponse
    {
        Gate::authorize('update', $task);

        $this->board->complete($task, $request->user());

        return redirect()->route('tasks.show', $task)->with('success', 'Task completed.');
    }

    public function destroy(Request $request, Task $task): RedirectResponse
    {
        Gate::authorize('update', $task);

        $this->board->reopen($task, $request->user());

        return redirect()->route('tasks.show', $task)->with('success', 'Task reopened.');
    }
}
