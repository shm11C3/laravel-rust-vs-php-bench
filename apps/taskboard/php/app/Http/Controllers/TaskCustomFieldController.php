<?php

namespace App\Http\Controllers;

use App\Http\Requests\UpdateTaskCustomFieldsRequest;
use App\Models\Task;
use App\Services\TaskBoard;
use Illuminate\Http\RedirectResponse;

class TaskCustomFieldController extends Controller
{
    public function update(UpdateTaskCustomFieldsRequest $request, Task $task, TaskBoard $board): RedirectResponse
    {
        $board->setCustomFieldValues($task, $request->values(), $request->user());

        return redirect()->route('tasks.show', $task)->with('success', 'Custom fields updated.');
    }
}
