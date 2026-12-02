<?php

namespace App\Http\Controllers;

use App\Http\Requests\MoveTaskRequest;
use App\Models\Task;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;

class TaskMoveController extends Controller
{
    public function store(MoveTaskRequest $request, Task $task, TaskBoard $board): RedirectResponse
    {
        $board->move($task, $request->column(), $request->position(), $request->user());

        return redirect()->route('projects.show', $task->project_id)->with('success', 'Task moved.');
    }
}
