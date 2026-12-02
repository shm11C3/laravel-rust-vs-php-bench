<?php

namespace App\Http\Controllers;

use App\Http\Requests\UpdateTaskLabelsRequest;
use App\Models\Task;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;

class TaskLabelController extends Controller
{
    public function update(UpdateTaskLabelsRequest $request, Task $task, TaskBoard $board): RedirectResponse
    {
        $board->syncLabels($task, $request->labelIds(), $request->user());

        return redirect()->route('tasks.show', $task)->with('success', 'Labels updated.');
    }
}
