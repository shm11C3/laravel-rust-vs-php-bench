<?php

namespace App\Http\Controllers;

use App\Models\Project;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\ValidationException;

class ProjectArchiveController extends Controller
{
    public function store(Project $project): RedirectResponse
    {
        Gate::authorize('archive', $project);

        if (! $project->isArchived()) {
            $project->update(['archived_at' => now()]);
            $project->audit('archived', $project->only(['key', 'name']));
        }

        return redirect()->route('projects.show', $project)->with('success', 'Project archived.');
    }

    /**
     * Restoring counts against the plan's project limit again.
     */
    public function destroy(Project $project): RedirectResponse
    {
        Gate::authorize('archive', $project);

        if ($project->isArchived()) {
            if (! $project->organization->hasRoomForProject()) {
                throw ValidationException::withMessages(['plan' => 'Your plan\'s project limit has been reached.']);
            }

            $project->update(['archived_at' => null]);
            $project->audit('unarchived', $project->only(['key', 'name']));
        }

        return redirect()->route('projects.show', $project)->with('success', 'Project restored.');
    }
}
