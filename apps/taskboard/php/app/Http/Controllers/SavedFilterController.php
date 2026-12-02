<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreSavedFilterRequest;
use App\Models\Project;
use App\Models\SavedFilter;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class SavedFilterController extends Controller
{
    public function index(Request $request, Project $project): Response
    {
        Gate::authorize('view', $project);

        return Inertia::render('SavedFilters/Index', [
            'project' => $project,
            'saved_filters' => $project->savedFilters()->whereBelongsTo($request->user())->orderBy('name')->get(),
        ]);
    }

    public function store(StoreSavedFilterRequest $request, Project $project): RedirectResponse
    {
        $project->savedFilters()->create([
            'user_id' => $request->user()->id,
            'name' => $request->validated('name'),
            'filters' => $request->filters(),
        ]);

        return redirect()->route('projects.saved-filters.index', $project)->with('success', 'Filter saved.');
    }

    public function destroy(SavedFilter $savedFilter): RedirectResponse
    {
        Gate::authorize('delete', $savedFilter);

        $savedFilter->delete();

        return redirect()->route('projects.saved-filters.index', $savedFilter->project_id)->with('success', 'Saved filter deleted.');
    }
}
