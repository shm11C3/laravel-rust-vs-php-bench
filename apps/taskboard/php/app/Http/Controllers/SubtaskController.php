<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreSubtaskRequest;
use App\Models\Task;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;

class SubtaskController extends Controller
{
    public function store(StoreSubtaskRequest $request, Task $task, TaskBoard $board): RedirectResponse
    {
        $board->create($task->project, $request->user(), [
            'title' => $request->validated('title'),
            'parent_id' => $task->id,
            'column_id' => $task->column_id,
        ], enforceWip: false);

        return redirect()->route('tasks.show', $task)->with('success', 'Subtask added.');
    }
}
