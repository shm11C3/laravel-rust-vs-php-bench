<?php

namespace App\Http\Controllers;

use App\Http\Requests\UpdateTaskAssignmentRequest;
use App\Models\Task;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;

class TaskAssignmentController extends Controller
{
    public function update(UpdateTaskAssignmentRequest $request, Task $task, TaskBoard $board): RedirectResponse
    {
        $board->assign($task, $request->assigneeId(), $request->user());

        return redirect()->route('tasks.show', $task)->with('success', 'Assignee updated.');
    }
}
