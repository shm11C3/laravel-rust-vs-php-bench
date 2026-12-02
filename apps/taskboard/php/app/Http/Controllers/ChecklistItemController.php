<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreChecklistItemRequest;
use App\Http\Requests\UpdateChecklistItemRequest;
use App\Models\ChecklistItem;
use App\Models\Task;
use App\Support\Ordering;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;

class ChecklistItemController extends Controller
{
    public function store(StoreChecklistItemRequest $request, Task $task): RedirectResponse
    {
        $task->checklistItems()->create([
            'body' => $request->validated('body'),
            'position' => $task->checklistItems()->count(),
        ]);

        return redirect()->route('tasks.show', $task)->with('success', 'Checklist item added.');
    }

    public function update(UpdateChecklistItemRequest $request, ChecklistItem $checklistItem): RedirectResponse
    {
        $checklistItem->update($request->validated());

        return redirect()->route('tasks.show', $checklistItem->task_id)->with('success', 'Checklist item updated.');
    }

    public function destroy(ChecklistItem $checklistItem): RedirectResponse
    {
        Gate::authorize('delete', $checklistItem);

        DB::transaction(function () use ($checklistItem) {
            $checklistItem->delete();

            $remaining = $checklistItem->task->checklistItems()->pluck('id')->all();
            ChecklistItem::resequence(Ordering::without($remaining, $checklistItem->id));
        });

        return redirect()->route('tasks.show', $checklistItem->task_id)->with('success', 'Checklist item removed.');
    }
}
