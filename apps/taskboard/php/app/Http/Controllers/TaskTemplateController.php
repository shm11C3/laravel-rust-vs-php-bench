<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreTaskTemplateRequest;
use App\Http\Requests\UpdateTaskTemplateRequest;
use App\Models\Label;
use App\Models\Project;
use App\Models\TaskTemplate;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class TaskTemplateController extends Controller
{
    public function index(Project $project): Response
    {
        Gate::authorize('viewAny', [TaskTemplate::class, $project]);

        return Inertia::render('Templates/Index', [
            'project' => $project,
            'templates' => $project->taskTemplates()->orderBy('name')->orderBy('id')->get(),
            'labels' => $project->labels()->orderBy('name')->get()->map(fn (Label $label) => $label->toRef()),
        ]);
    }

    public function store(StoreTaskTemplateRequest $request, Project $project): RedirectResponse
    {
        $project->taskTemplates()->create($request->templateAttributes());

        return redirect()->route('projects.templates.index', $project)->with('success', 'Template created.');
    }

    public function update(UpdateTaskTemplateRequest $request, TaskTemplate $template): RedirectResponse
    {
        $template->update($request->templateAttributes());

        return redirect()->route('projects.templates.index', $template->project_id)->with('success', 'Template updated.');
    }

    public function destroy(TaskTemplate $template): RedirectResponse
    {
        Gate::authorize('delete', $template);

        $template->delete();

        return redirect()->route('projects.templates.index', $template->project_id)->with('success', 'Template deleted.');
    }
}
