<?php

namespace App\Http\Controllers\Api\V1;

use App\Http\Controllers\Controller;
use App\Http\Requests\StoreTimeEntryRequest;
use App\Models\Task;
use App\Models\TimeEntry;
use Illuminate\Http\JsonResponse;
use Illuminate\Support\Facades\Gate;

class TimeEntryController extends Controller
{
    /**
     * Every entry, newest spent_on first as on the web page, with the total.
     */
    public function index(Task $task): JsonResponse
    {
        Gate::authorize('view', $task);

        $entries = $task->timeEntries()
            ->with('user:id,name')
            ->orderByDesc('spent_on')
            ->orderByDesc('id')
            ->get();

        return response()->json([
            'data' => $entries->map(fn (TimeEntry $entry) => $this->entry($entry)),
            'total_minutes' => $entries->sum('minutes'),
        ]);
    }

    public function store(StoreTimeEntryRequest $request, Task $task): JsonResponse
    {
        $entry = $task->timeEntries()->create([
            ...$request->validated(),
            'user_id' => $request->user()->id,
        ]);

        return response()->json(['data' => $this->entry($entry->load('user:id,name'))], 201);
    }

    /**
     * @return array<string, mixed>
     */
    private function entry(TimeEntry $entry): array
    {
        return [
            'id' => $entry->id,
            'spent_on' => $entry->spent_on->toDateString(),
            'minutes' => $entry->minutes,
            'note' => $entry->note,
            'user' => $entry->user->toRef(),
            'created_at' => $entry->created_at,
        ];
    }
}
