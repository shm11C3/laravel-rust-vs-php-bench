<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreTimeEntryRequest;
use App\Http\Resources\TaskSummaryResource;
use App\Models\Task;
use App\Models\TimeEntry;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class TimeEntryController extends Controller
{
    public function index(Request $request, Task $task): Response
    {
        Gate::authorize('view', $task);

        $entries = $task->timeEntries()
            ->with('user:id,name')
            ->orderByDesc('spent_on')
            ->orderByDesc('id')
            ->get();

        return Inertia::render('TimeEntries/Index', [
            'task' => (new TaskSummaryResource($task->loadSummary()))->resolve($request),
            'entries' => $entries->map(fn (TimeEntry $entry) => [
                'id' => $entry->id,
                'spent_on' => $entry->spent_on->toDateString(),
                'minutes' => $entry->minutes,
                'note' => $entry->note,
                'user' => $entry->user->toRef(),
                'can_delete' => $request->user()->can('delete', $entry),
            ]),
            'total_minutes' => $entries->sum('minutes'),
        ]);
    }

    public function store(StoreTimeEntryRequest $request, Task $task): RedirectResponse
    {
        $task->timeEntries()->create([
            ...$request->validated(),
            'user_id' => $request->user()->id,
        ]);

        return redirect()->route('tasks.time-entries.index', $task)->with('success', 'Time logged.');
    }

    public function destroy(TimeEntry $timeEntry): RedirectResponse
    {
        Gate::authorize('delete', $timeEntry);

        $timeEntry->delete();

        return redirect()->route('tasks.time-entries.index', $timeEntry->task_id)->with('success', 'Time entry deleted.');
    }
}
