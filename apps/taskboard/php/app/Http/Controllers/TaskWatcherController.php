<?php

namespace App\Http\Controllers;

use App\Models\Task;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

class TaskWatcherController extends Controller
{
    public function store(Request $request, Task $task): RedirectResponse
    {
        Gate::authorize('comment', $task);

        $task->watchers()->syncWithoutDetaching([$request->user()->id]);

        return redirect()->route('tasks.show', $task)->with('success', 'You are watching this task.');
    }

    public function destroy(Request $request, Task $task): RedirectResponse
    {
        Gate::authorize('comment', $task);

        $task->watchers()->detach($request->user()->id);

        return redirect()->route('tasks.show', $task)->with('success', 'You stopped watching this task.');
    }
}
