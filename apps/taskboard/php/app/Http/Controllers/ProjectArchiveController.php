<?php

namespace App\Http\Controllers;

use App\Models\Project;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;

class ProjectArchiveController extends Controller
{
    public function store(Project $project): RedirectResponse
    {
        Gate::authorize('archive', $project);

        if (! $project->isArchived()) {
            $project->update(['archived_at' => now()]);
        }

        return redirect()->route('projects.show', $project)->with('success', 'Project archived.');
    }

    public function destroy(Project $project): RedirectResponse
    {
        Gate::authorize('archive', $project);

        $project->update(['archived_at' => null]);

        return redirect()->route('projects.show', $project)->with('success', 'Project restored.');
    }
}
