<?php

namespace App\Http\Controllers;

use App\Models\Milestone;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;

class MilestoneClosureController extends Controller
{
    /**
     * Closing a closed milestone keeps its original closed_at.
     */
    public function store(Milestone $milestone): RedirectResponse
    {
        Gate::authorize('update', $milestone);

        if (! $milestone->isClosed()) {
            $milestone->update(['closed_at' => now()]);
        }

        return redirect()->route('milestones.show', $milestone)->with('success', 'Milestone closed.');
    }

    public function destroy(Milestone $milestone): RedirectResponse
    {
        Gate::authorize('update', $milestone);

        $milestone->update(['closed_at' => null]);

        return redirect()->route('milestones.show', $milestone)->with('success', 'Milestone reopened.');
    }
}
