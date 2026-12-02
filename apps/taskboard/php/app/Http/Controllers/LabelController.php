<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreLabelRequest;
use App\Http\Requests\UpdateLabelRequest;
use App\Models\Label;
use App\Models\Project;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class LabelController extends Controller
{
    public function index(Project $project): Response
    {
        Gate::authorize('viewAny', [Label::class, $project]);

        return Inertia::render('Labels/Index', [
            'project' => $project,
            'labels' => $project->labels()->withCount('tasks')->orderBy('name')->get(),
        ]);
    }

    public function store(StoreLabelRequest $request, Project $project): RedirectResponse
    {
        $project->labels()->create($request->validated());

        return redirect()->route('projects.labels.index', $project)->with('success', 'Label created.');
    }

    public function update(UpdateLabelRequest $request, Label $label): RedirectResponse
    {
        $label->update($request->validated());

        return redirect()->route('projects.labels.index', $label->project_id)->with('success', 'Label updated.');
    }

    public function destroy(Label $label): RedirectResponse
    {
        Gate::authorize('delete', $label);

        $label->delete();

        return redirect()->route('projects.labels.index', $label->project_id)->with('success', 'Label deleted.');
    }
}
