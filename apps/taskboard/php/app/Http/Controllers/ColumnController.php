<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreColumnRequest;
use App\Http\Requests\UpdateColumnRequest;
use App\Models\Column;
use App\Models\Project;
use App\Support\Ordering;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\ValidationException;

class ColumnController extends Controller
{
    public function store(StoreColumnRequest $request, Project $project): RedirectResponse
    {
        $project->columns()->create([
            ...$request->validated(),
            'position' => $project->columns()->count(),
        ]);

        return redirect()->route('projects.show', $project)->with('success', 'Column added.');
    }

    public function update(UpdateColumnRequest $request, Column $column): RedirectResponse
    {
        $column->update($request->validated());

        return redirect()->route('projects.show', $column->project_id)->with('success', 'Column updated.');
    }

    public function destroy(Column $column): RedirectResponse
    {
        Gate::authorize('delete', $column);

        if ($column->tasks()->exists()) {
            throw ValidationException::withMessages([
                'column' => 'Move or delete the tasks in this column first.',
            ]);
        }

        DB::transaction(function () use ($column) {
            $column->delete();

            $remaining = $column->project->columns()->pluck('id')->all();
            Column::resequence(Ordering::without($remaining, $column->id));
        });

        return redirect()->route('projects.show', $column->project_id)->with('success', 'Column deleted.');
    }
}
