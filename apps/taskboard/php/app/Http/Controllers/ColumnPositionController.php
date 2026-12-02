<?php

namespace App\Http\Controllers;

use App\Http\Requests\UpdateColumnPositionRequest;
use App\Models\Column;
use App\Support\Ordering;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\DB;

class ColumnPositionController extends Controller
{
    public function update(UpdateColumnPositionRequest $request, Column $column): RedirectResponse
    {
        DB::transaction(function () use ($request, $column) {
            $ids = $column->project->columns()->lockForUpdate()->pluck('id')->all();

            Column::resequence(Ordering::move($ids, $column->id, $request->integer('position')));
        });

        return redirect()->route('projects.show', $column->project_id)->with('success', 'Column moved.');
    }
}
